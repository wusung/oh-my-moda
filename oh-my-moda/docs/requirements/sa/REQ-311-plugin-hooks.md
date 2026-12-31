# REQ-311：執行外掛附的 hook

**狀態：** PM 已採用（2026-12-23；OQ-1～3 照建議裁決）。**任務：** SA-348；FR-311-08 的設定檔部分由 D-209 先做。實作等 D-196、D-201 合入。
**相關：** REQ-004（判定、逾時）、REQ-309（其他事件）、REQ-305（HTTP hook）、REQ-145（`onFailure`）、REQ-167、REQ-165（managed 限制）、REQ-293（資料夾信任）、REQ-051（safe mode）、REQ-021（`--bare`）、REQ-044、REQ-045（單次載入外掛）、REQ-063（外掛管理）、REQ-281（`/reload-plugins`）。

# 功能描述
外掛可以附帶 hook，例如擋下危險命令。外掛載入後，ommd 必須像 Claude Code 一樣執行這些 hook；無法執行時必須讓使用者知道。

# 使用者故事
作為安裝把關外掛的使用者，我希望它的 `PreToolUse` 真的會擋下命令；載入失敗時我要看到警告，而不是以為有保護。

# 現況（ommd，main 建置，stub 實跑，2026-12-23）

| 情境 | 結果 |
|---|---|
| `--plugin-dir` 或 `plugin install`，外掛含技能與 exit 2 的 `PreToolUse` | 技能載入，hook 沒有執行，命令照樣執行，沒有警告 |
| **只有 hook、沒有技能的外掛** | 無法載入：`--plugin-dir` 印出 `no plugins found`，結束碼 1；`plugin install` 失敗 |
| `hooks/hooks.json` 不是合法 JSON | 照常載入，沒有警告；`plugin validate` 回報 valid |
| `plugin install` 的輸出 | 只列元件數，沒有提到 hook |

讀碼另發現：
- hook 設定沒有 `args` 欄位。使用 `args` 的 hook 會只執行 `command`，參數全部遺失。
- 解壓縮 `.zip` 時不保留執行權限，外掛腳本無法直接執行。
- 已安裝外掛的任一技能與已載入的技能同名時，整個外掛略過。加入 hook 後，把關的 hook 會一起消失。

# Claude Code 行為（2.1.357，2026-12-23）
〔實〕為本機 stub 實測，〔文〕為官方文件（plugins 的 components、manifest-reference、loading、troubleshooting，以及 hooks、permissions）。

## 來源與合併

| 情境 | 結果 |
|---|---|
| `hooks/hooks.json`；manifest `hooks` 為物件、`./` 路徑，或兩者混合的陣列 | 都執行〔實〕 |
| 兩者並存 | 合併，全部執行〔實〕 |
| manifest 指向 `./hooks/hooks.json`，或兩處有相同命令 | 只執行一次〔實〕 |
| 只有 hook 的外掛；沒有 manifest 的外掛 | 照常執行〔實〕 |
| 檔案格式 | 最外層須有 `hooks` 鍵；manifest 內的物件不包這一層〔文，實測相符〕 |
| `.zip` | 執行，保留檔案的執行權限〔實〕 |
| 與設定檔 hook 並存 | 都執行。同一命令在設定檔與外掛各有一份時執行兩次〔實〕 |
| 兩個外掛 | 都執行；**同名**時只執行其中一個的 hook〔實〕 |

## 執行〔實〕
- 環境變數：`CLAUDE_PLUGIN_ROOT`（外掛目錄）、`CLAUDE_PLUGIN_DATA`（`~/.claude/plugins/data/<id>/`，會自動建立）、`CLAUDE_PROJECT_DIR`。`<id>` 在單次載入時為 `g-inline`，安裝時為 `g-m`（`g@m` 轉換而來）。
- 工作目錄是會話目錄，不是外掛目錄。
- **shell 寫法不做文字代換**，由 shell 展開環境變數：單引號內的 `${CLAUDE_PLUGIN_ROOT}` 保持原文；外掛目錄名稱含 `$(…)` 時不會執行。
- `args` 寫法不經 shell，變數代換後每個元素是一個參數。
- 外掛路徑含空白而沒加引號時，路徑會被切斷。上例中 `sh` 以 2 結束，因此擋下工具。
- `${user_config.KEY}` 用在 shell 寫法時，hook 失敗並說明，命令照常執行。

## 訊息

| 情況 | 內容 |
|---|---|
| exit 2 | `PreToolUse:Bash hook error: [<命令>]: <stderr>`，空一行後 `This hook comes from the g@inline plugin.`〔實〕 |
| 決策 `ask` | 理由後加 `[plugin:g]`〔實〕 |
| 決策 `deny`、`onFailure: "block"` | 沒有外掛名稱〔實〕 |
| `/hooks` | 列出來源 `Plugin hooks` 與外掛名稱〔實〕 |

## 失敗

| 情況 | 結果〔實〕 |
|---|---|
| `hooks.json` 不是合法 JSON | 該檔不載入；manifest 的 hook 與技能照常 |
| 不明事件；非把關事件的格式或類型錯誤 | 只忽略該筆 |
| `PreToolUse`、`PermissionRequest` 的格式或類型錯誤；這些事件寫在 `hooks` 鍵之外 | **整個外掛不載入** |
| manifest 路徑不存在，或解析後在外掛目錄之外（含符號連結） | 該筆不載入，其他照常 |
| manifest 路徑沒有 `./` 開頭；`hooks` 型別錯誤 | 整個外掛不載入 |
| `hooks/hooks.json` 本身是指向外部的符號連結 | 照常載入 |
| 腳本不存在（127）或沒有執行權限（126） | hook 失敗，工具照常執行；`onFailure: "block"` 時擋下 |
| 會話中外掛目錄消失 | hook 失敗：`Plugin directory does not exist: …`；`onFailure: "block"` 時擋下 |
| 外掛的 `UserPromptSubmit`，或任何 `Stop` hook：exit 2、stdout 空白，stderr 含 `No such file` 或 `can't open` | 視為腳本遺失，不擋〔文；`Stop` 與 `UserPromptSubmit` 實測相符〕 |

上述載入錯誤在 `-p` 只寫 debug log，stderr 沒有任何訊息。互動模式在 `/plugin` 的 Errors 分頁顯示。

## 生效時機

| 動作 | 進行中的會話 | 新會話 |
|---|---|---|
| 安裝、啟用 | `/reload-plugins` 後生效〔文〕 | 執行〔實〕 |
| 停用、移除 | 繼續執行，`/reload-plugins` 後停止（停用為實測） | 不執行〔實〕 |
| 編輯 `hooks.json` | 沿用舊內容〔實〕 | 使用新內容〔文〕 |
| 更新 | 沿用舊版路徑，直到 `/reload-plugins`〔文〕 | 使用新版〔文〕 |

## 信任與政策

| 情境 | 結果 |
|---|---|
| 互動，未信任的資料夾 | 信任前不執行；選 Yes 後 `SessionStart` 才觸發；選 No 完全不執行〔實〕 |
| `-p`，未信任的資料夾 | 使用者安裝的外掛照常執行，包含以專案範圍啟用者〔實〕 |
| repo 內 `.claude/skills/` 的外掛 | 資料夾確切受信任才載入；`-p` 也一樣〔實〕 |
| 安裝 | `/plugin` 面板警告外掛可在電腦上執行程式碼；`claude plugin install` 沒有提示〔實〕 |
| `disableAllHooks`（使用者設定） | 不執行；managed 強制啟用的外掛照常〔實〕 |
| `allowManagedHooksOnly` | 只有 managed 強制啟用的外掛執行，`--plugin-dir` 也擋下〔實〕 |
| `strictPluginOnlyCustomization` | 外掛 hook 執行，使用者的不執行〔實〕 |
| `--bare`、`--safe-mode` | 不執行；managed 強制啟用的外掛照常〔實〕 |

# 功能需求 (FR)

## 載入
- **FR-311-01 來源：** 支援 `hooks/hooks.json` 與 manifest `hooks` 的物件、路徑與陣列，合併規則照上表。適用 `--plugin-dir`、`--plugin-url` 與已安裝並啟用的外掛。
- **FR-311-02 只有 hook 的外掛：** 沒有技能也能安裝、載入與通過驗證。技能與 hook 都沒有時才回報找不到內容。
- **FR-311-03 技能同名：** 只略過衝突的技能，hook 照常載入。不得因技能同名而略過整個外掛。**PM 裁決（2027-01-01，D-396）：「略過衝突的技能」只適用同名外掛；不同外掛的同名技能依 AC-291-16b 兩個 `外掛:名稱` 都可用，裸名 `/名稱` 命令列者優先。**
- **FR-311-04 外掛同名：** 同一名稱只執行一個外掛的 hook，順序為 managed 強制啟用、命令列指定、已安裝。被略過者警告一次。
- **FR-311-05 `.zip`：** 解壓縮時保留執行權限，不保留 setuid、setgid。會話期間保留解壓縮目錄。

## 執行
- **FR-311-06 變數：** 提供 `CLAUDE_PLUGIN_ROOT`、`CLAUDE_PLUGIN_DATA`、`CLAUDE_PROJECT_DIR`。資料目錄為 `~/.ommd/plugins/data/<id>/`，首次使用時建立，權限 0700；`<id>` 的轉換照 CC。移除外掛時刪除，更新時保留。
- **FR-311-07 shell 寫法：** 以環境變數交給 shell 展開，**不得把路徑代換進命令字串**。
- **FR-311-08 `args` 寫法：** command hook 支援 `args`，設定檔與外掛都適用。`command` 與每個元素各自代換上述變數，直接執行，不經 shell。
- **FR-311-09 工作目錄與金鑰：** 工作目錄為會話目錄。子程序依 D-116 不繼承使用者的金鑰。
- **FR-311-10 `${user_config.*}`：** ommd 尚無外掛設定值，用到時該 hook 依失敗處理並說明，不執行命令。
- **FR-311-11 順序與合併：** 依 managed、使用者、專案、local、外掛（載入順序）排列；同一外掛內先 `hooks/hooks.json`，後 manifest。判定與合併依 REQ-004 FR-004-07～15，外掛 hook 不得另走一套。去重只在同一外掛內，不跨設定檔或其他外掛。
- **FR-311-12 事件與類型：** 與設定檔 hook 相同，目前為 `PreToolUse`、`Stop`、`Interrupt`，其他事件隨 REQ-309 開放。類型支援 command 與 HTTP；HTTP 受 REQ-305 的網址與變數清單限制。子代理內同樣執行。
- **FR-311-13 不支援的內容：** 沿用 D-201 的警告，路徑為外掛的設定檔。`if`、`async` 等尚未支援的欄位也要警告，因為忽略後行為會不同。
- **FR-311-14 腳本遺失：** 外掛的 `UserPromptSubmit` 與所有 `Stop`、`SubagentStop` hook 依上節「失敗」最後一列，視為失敗而不擋。`PreToolUse` 不適用，exit 2 一律擋下。
- **FR-311-15 訊息：** 訊息照上節「訊息」。ommd 的名稱沒有市集時只寫外掛名稱。外掛名稱顯示前移除控制字元。`ommd hooks` 列出外掛 hook 與來源。

## 生效時機
- **FR-311-16：** hook 在會話啟動時讀取一次，之後安裝、啟用、停用、移除、更新或編輯都從下一個會話生效。`/reload-plugins`（REQ-281）支援後可立即套用。
- **FR-311-17：** `ommd plugin install`、`enable`、`update`、`disable`、`uninstall` 在外掛含 hook 時，說明進行中的會話不受影響。

## 信任與政策
- **FR-311-18 資料夾信任：** 互動模式在信任前不執行任何外掛 hook（REQ-293）。`-p` 照常執行使用者安裝或命令列指定的外掛。日後支援 repo 內的外掛或專案層啟用時，內容來自 repo 的外掛只在確切受信任後載入，包含 `-p`。
- **FR-311-19 政策：** 照上節「信任與政策」的表，沿用 REQ-309 FR-309-21 的共用判定。強制啟用依 REQ-167 FR-167-04 以完整的 `plugin@marketplace` 比對。
- **FR-311-20 安裝時告知（ommd 自訂）：** `ommd plugin install` 與 `update` 列出 hook 的事件與數量，並說明這些命令會以使用者權限執行。`--json` 增加 `hooks` 欄位。不增加詢問。`plugin details` 列出事件、matcher 與命令。
- **FR-311-21 升級時告知（ommd 自訂）：** 升級後首次啟動，若已啟用的外掛含有 hook，在執行任何外掛 hook 之前於 stderr（互動模式為畫面）顯示一次：外掛名稱、事件與數量、停用指令。`-p` 的 stdout 與結束碼不變。告知後照常執行。新安裝的外掛不重複告知。寫入 changelog。

## 失敗處理
- **FR-311-22 載入失敗：** 範圍照上節「失敗」。**每個錯誤都要在 stderr 警告**，指出外掛、檔案、原因，以及它的 hook 沒有執行（ommd 自訂：CC 在 `-p` 不顯示，使用者會誤以為有保護）。不得回顯 hook 內容。
- **FR-311-23 命令列指定的外掛：** `--plugin-dir`、`--plugin-url` 的外掛整個無法載入時，沿用 ommd 現行做法，結束碼 1。只有部分內容失敗時警告並繼續（見 OQ-1）。
- **FR-311-24 路徑：** manifest 的路徑須以 `./` 開頭，解析符號連結後仍在外掛目錄內。`hooks/hooks.json` 照 CC 不檢查。
- **FR-311-25 會話中目錄消失：** hook 依失敗處理，訊息指出外掛與路徑。`onFailure: "block"` 時擋下。
- **FR-311-26 `plugin validate`：** 檢查 JSON 語法、最外層 `hooks` 鍵、事件、類型、路徑，以及沒加引號的 `${CLAUDE_PLUGIN_ROOT}`（警告）。會讓 hook 不載入的錯誤，結束碼非零。

# 與既有 REQ 的核對

| REQ | 結果 |
|---|---|
| REQ-309 | 一致。matcher、輸入與新事件都直接適用 |
| REQ-167 | 一致。FR-167-07 等待的外掛 hook 由本 REQ 提供，AC-167-04 可改為端對端驗收 |
| REQ-021 | 一致。`--bare` 不執行外掛 hook；managed 強制啟用者照常，已實測 |
| REQ-051 | 一致。K8「強制啟用外掛的 hooks 照常」由文件改為已實測 |
| REQ-293 | 一致。外掛 hook 比照「settings 檔的 hooks」 |
| REQ-004 | D-196 的來源標示 `[plugin:<名稱>]` 可直接使用 |

# 非功能需求 (NFR)
- **NFR-311-01：** 沒有外掛含 hook 時，不新增子程序，也不建立資料目錄。
- **NFR-311-02：** 載入邏輯放獨立模組，產生與設定檔相同的 hook 結構；執行端只多一個來源欄位。

# 驗收條件（可測試）
共同條件：隔離 HOME、本機 stub、假金鑰，工作目錄在磁碟上。以標記檔判斷 hook 與命令是否執行。

- **AC-311-01（來源）：** 檔案、物件、路徑、陣列、兩者並存 → 每個 hook 各執行一次；重複指向同一檔或同一命令 → 一次。
- **AC-311-02（載入方式）：** `--plugin-dir` 目錄與 `.zip`、`--plugin-url`、`plugin install` 後的新會話 → exit 2 都擋下 bypassPermissions 的 Bash。
- **AC-311-03（只有 hook）：** 安裝、載入與驗證成功，並擋下命令。
- **AC-311-04（技能同名）：** 已安裝外掛的技能與命令列外掛同名 → 前者的 hook 仍擋下命令。
- **AC-311-05（變數）：** 三個變數正確，資料目錄已建立，工作目錄為會話目錄。
- **AC-311-06（路徑）：** 目錄名稱含空白 → 加引號與 `args` 寫法都成功；名稱含 `$(touch evil)`、單引號、雙引號 → 沒有產生 `evil`，腳本仍可執行。
- **AC-311-07（`args`）：** 設定檔與外掛各一例，參數 `x y`、`$HOME`、`;` 原樣收到。
- **AC-311-08（`.zip` 權限）：** 壓縮檔內的可執行腳本可直接執行；setuid 位元已移除。
- **AC-311-09（訊息）：** exit 2 的工具結果含 `This hook comes from the`；`ask` 的詢問畫面含 `[plugin:g]`。
- **AC-311-10（合併）：** 設定檔 `allow`、外掛 `deny` → 擋下；相反也擋下。設定檔與外掛有相同命令 → 執行兩次。
- **AC-311-11（格式錯誤）：** 壞 JSON → 技能與 manifest 的 hook 照常，stderr 有警告；`PreToolUse` 類型錯誤或缺少 `hooks` 鍵 → 整個外掛不載入並警告；`Stop` 類型錯誤 → 只略過該筆。
- **AC-311-12（路徑越界）：** `./../x.json`、指向外部的符號連結、不存在的檔案 → 該筆不執行並警告，其他 hook 照常。
- **AC-311-13（執行失敗）：** 腳本不存在、沒有執行權限、會話中移走外掛目錄 → 命令執行並顯示失敗；加 `onFailure: "block"` → 三者都擋下。
- **AC-311-14（生效時機）：** 會話中停用 → 同一會話仍執行，新會話不執行；重新啟用 → 執行；移除 → 不執行。
- **AC-311-15（信任）：** 互動、未信任 → 對話框期間沒有 hook 執行；選 No → 仍沒有；選 Yes → 之後的工具呼叫觸發。`-p` 未信任 → 執行。
- **AC-311-16（政策）：** `disableAllHooks`、`allowManagedHooksOnly`、`--bare`、`--safe-mode` → 不執行；managed 強制啟用的同一外掛 → 都執行；同名但不同市集 → 不執行。
- **AC-311-17（告知）：** 安裝含 hook 的外掛 → 輸出含事件與數量，`--json` 有 `hooks`。舊登錄檔含已啟用外掛 → 首次啟動先顯示告知再執行 hook，第二次不顯示，`-p` 的 stdout 不變。
- **AC-311-18（不支援的內容）：** 外掛含 `if`、不支援的事件與類型 → 各警告一次，支援的 hook 照常。
- **AC-311-19（HTTP）：** 網址不在 `allowedHttpHookUrls` → 沒有請求。
- **AC-311-20（validate）：** 壞 JSON → 結束碼非零；沒加引號的變數 → 警告，結束碼 0。
- **AC-311-21（金鑰）：** hook 印出環境變數 → 不含 `OMMD_API_KEY` 等 D-116 列出的名稱。

# 分批建議

| 批次 | 內容 | 前置 |
|---|---|---|
| 1 | 載入、執行、訊息、失敗、信任、政策、告知：FR-311-01～07、09～13、15～25，不含 `/reload-plugins` | D-196、D-201 |
| 2 | `args` 寫法：FR-311-08 | 可獨立先做、先出版，但不得晚於批次 1（PM 裁決，2026-12-23；D-209 已合入） |
| 3 | `plugin validate`：FR-311-26 | 無 |
| 4 | 腳本遺失的例外：FR-311-14 | 批次 1；`UserPromptSubmit`、`SubagentStop` 隨 REQ-309 |

- 批次 1 不可拆成「先執行、後告知」：升級告知必須在第一次執行外掛 hook 的版本就存在。
- 批次 1 合入時移除 D-201 對外掛 hook 的整體警告。`args` 尚未合入時，用到它的 hook 必須警告並依失敗處理，不得只執行 `command`。

# 不做
- 技能與子代理 frontmatter 的 hook、JavaScript 形式的 mod、monitors。
- `user_config` 選項、`CLAUDE_PLUGIN_OPTION_*`。
- repo 內的外掛與專案層 `enabledPlugins`：ommd 尚不支援，信任規則先定在 FR-311-18。

# 開放問題（PM 已裁決，2026-12-23）
- **裁決：** OQ-1 部分失敗時警告後繼續，整個無法載入時結束碼 1。OQ-2 只告知、不詢問。OQ-3 三項全部核准。
- **OQ-1：命令列指定的外掛有部分 hook 載入失敗時，是否結束？** CC 靜默繼續。建議警告後繼續，與 CC 結果相同；整個外掛無法載入時維持 ommd 現行的結束碼 1。
- **OQ-2：升級後是否先取得同意才執行？** 建議只告知、不詢問：使用者安裝時已信任外掛，CC 也直接執行；若等待同意，`-p` 的把關 hook 會繼續無效。
- **OQ-3：「ommd 自訂」項目是否核准？** FR-311-20 安裝時告知、FR-311-21 升級時告知、FR-311-22 載入失敗一律警告。

# 建議里程碑
v0.12.0。

# 變更紀錄
- 2026-12-23：初版（SA，SA-348）。
- 2026-12-23：PM 採用，裁決 OQ-1～3；`args` 遺失經 PM 實測確認影響設定檔的 hook，另立 D-209。
