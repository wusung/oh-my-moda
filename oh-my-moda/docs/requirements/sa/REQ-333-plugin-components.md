# REQ-333：外掛附的 MCP 伺服器、代理與命令

**狀態：** 已採用（PM 2026-12-24，37f7cf48f）。**任務：** SA-383（第 0 批）、SA-384（第 1 批）、SA-385（第 2 批）、SA-386（第 3 批）。
**來源：** https://code.claude.com/docs/en/plugins/components 、manifest-reference、mcp、sub-agents （2026-12-24 擷取）。實測：CC 2.1.358、ommd main（2026-12-24 14:34 建置），隔離 HOME、本機 stub 與 MCP 伺服器、假金鑰。
**相關：** REQ-063（外掛命令）、REQ-311（外掛的 hook）、REQ-332（代理定義檔）、REQ-334（外掛設定值）、REQ-291（技能與命令清單）、REQ-296（`-p` 斜線命令）、REQ-299（MCP 變數展開）、REQ-115／REQ-295（MCP 政策）、REQ-287（工具命名）、REQ-302（內容中的變數）。

# 功能描述
外掛除了技能，還能提供 MCP 伺服器、代理與命令。外掛啟用後，這些元件自動可用，不需另外設定。

# 使用者故事
- 我安裝單位的資料庫外掛，模型立刻能用其中的查詢工具，不必自己編輯 `.mcp.json`。
- 外掛有 ommd 尚未支援的元件時，我會被告知，不會以為它已經生效。

# 現況與 Claude Code 行為
輸出在 `/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/patrol-1224c/out/`：`p1.txt`（元件）、`p2.txt`（邊界）、`p4.txt`（安裝後）、`p5.txt`（ommd 管理命令）；測試程式為上一層的同名檔案。

**ommd：** 只載入技能與 hook 警告。

| 外掛內容 | ommd 的結果 |
|---|---|
| 技能加上 MCP、代理、命令 | 只有技能可用，**其他元件沒有任何提示** |
| 只有 MCP，或只有代理 | `--plugin-dir` 以 `no plugins found` exit 1 |

**CC 的 MCP 伺服器：**

| # | 條件 | 結果 |
|---|---|---|
| M1 | 外掛根目錄的 `.mcp.json`，有或沒有外層 `mcpServers` | 都載入 |
| M2 | manifest 的 `mcpServers` 為物件、路徑或陣列 | 與 `.mcp.json` 合併；同名時用 manifest 的 |
| M3 | 名稱 | 工具為 `mcp__plugin_demo_s1__ping`，伺服器為 `plugin:demo:s1`；鍵 `my srv.x` 變成 `my_srv_x` |
| M4 | 變數 | `command`、`args`、`env` 代換 `${CLAUDE_PLUGIN_ROOT}`、`${CLAUDE_PLUGIN_DATA}`、`${CLAUDE_PROJECT_DIR}`、`${VAR}`、`${VAR:-預設}`；沒有值的 `${NOPE}` 保留原文 |
| M5 | 行程環境 | 有上述三個 `CLAUDE_` 變數；工作目錄為會話目錄，`cwd` 欄位沒有作用 |
| M6 | 相對路徑的 `command`（`./go.sh`） | 沒有啟動；推論是以會話目錄解析 |
| M7 | `.mcp.json` 中部分伺服器的設定無效，或 `.mcp.json` 不是有效 JSON | 略過該項，技能與其他伺服器照常；`-p` 沒有提示 |
| M7b | manifest `mcpServers` 行內某個伺服器的設定無效（`docs/architecture/SA-384/design.md`，探針 `bad-entries-manifest`） | **整個外掛不載入** |
| M8 | manifest 路徑指到外掛目錄之外 | **整個外掛不載入** |
| M9 | 預設權限模式 | 需要核准；allow 規則寫 `mcp__plugin_demo_s1` 或完整工具名稱才有效，寫 `mcp__s1__ping` 無效 |
| M10 | deny 規則 `mcp__plugin_demo_s1` | 工具不列給模型，伺服器仍啟動 |
| M11 | 其他來源有相同的命令與參數 | 只啟動一個，用其他來源的；兩個外掛相同時用先載入的 |
| M12 | 其他來源同名（`s1`）但命令不同 | 兩個都啟動 |
| M13 | `deniedMcpServers` 的名稱為 `plugin:demo:s1`，或命令相符 | 不啟動；名稱寫 `s1` 無效 |
| M14 | `allowedMcpServers` 沒有列出 | 不啟動 |
| M15 | `disabledMcpServers` 列出 `plugin:demo:s1` | 不啟動 |
| M16 | `--strict-mcp-config`、`--bare`、`--safe-mode` | 不啟動 |
| M17 | 已安裝的外掛，資料夾未受信任，`-p` | 照常啟動 |

**CC 的代理與命令：**

| # | 條件 | 結果 |
|---|---|---|
| G1 | `agents/top.md`（`name: toppy`）、`agents/rev/sec.md`（沒有 `name`） | `demo:toppy`、`demo:rev:sec` |
| G2 | manifest `agents` 列出 `./custom/x/one.md` | 名稱為 `demo:one`；`agents/` 目錄不再掃描 |
| G3 | YAML 無法解析 | 未載入。文件說仍可能以檔名載入，與實測不同 |
| G4 | `--agent toppy`（不含前綴） | 找得到；使用者層有同名代理時用使用者層的 |
| G5 | 代理檔的 `permissionMode: bypassPermissions`、`hooks`、`mcpServers` | 都忽略。`permissionMode` 為文件內容：`bypassPermissions` 對任何代理都無效（REQ-332），實測無法區分 |
| G6 | `commands/about.md`、`commands/db/migrate.md` | `/demo:about`、`/demo:db:migrate`；`$ARGUMENTS` 與路徑變數照常代換 |
| G7 | manifest `commands` 為物件（`content` 或 `source`） | 依物件定義；`commands/` 目錄不再掃描 |

# 功能需求（FR）
## 提示（第 0 批）
- **FR-333-01 未支援的元件：** 外掛含有 ommd 尚未載入的元件（MCP、代理、命令、LSP、monitors、輸出風格等）時，載入與安裝都警告一次，列出外掛名稱、元件種類與數量。各批完成後移除對應的警告。
- **FR-333-02 沒有技能的外掛：** 只要含有任一種 CC 支援的元件，就能安裝、載入與通過驗證。完全沒有元件時才回報找不到內容。與 REQ-311 FR-311-02 使用同一個判定。

## MCP 伺服器
- **FR-333-03 載入：** 依 M1、M2、M7、M7b，適用 `--plugin-dir`、`--plugin-url` 與已安裝並啟用的外掛。M7b 時整個外掛（含技能）不載入，stderr 指出外掛、檔案、伺服器名稱與原因，不含設定值（PM 2026-12-31：照 CC）。被略過的伺服器在 stderr 或 `/mcp` 指出名稱與原因（CC 在 `-p` 沒有提示，ommd 自訂）。`.mcpb`、`.dxt` 不在本 REQ，依 FR-333-01 警告。
- **FR-333-04 路徑：** manifest 的路徑經過符號連結解析後必須在外掛目錄內，否則依 M8 不載入整個外掛，並說明原因。
- **FR-333-05 命名：** 依 M3。權限規則、hook matcher、技能與代理的工具清單都使用這個名稱（M9、M10）。
- **FR-333-06 展開：** 先代換三個 `CLAUDE_` 變數，再依 REQ-299 展開環境變數，包含遠端伺服器的憑證規則。每個 `args` 元素代換後仍是一個參數，不經 shell。
- **FR-333-07 環境：** 依 M5。繼承的金鑰依 D-116 移除（CC 會傳入，ommd 自訂）。`${CLAUDE_PLUGIN_DATA}` 的位置與權限依 REQ-311 FR-311-06，內容不得包含其他外掛的資料。
- **FR-333-08 重複：** 比對展開後的命令與參數，或正規化後的網址（REQ-115）；依比對對象決定是否看 `env`：
  - **外掛之間（含同一外掛內）：** 命令、參數、`env` 都相同才算重複，只啟動先載入的；`env` 不同則都啟動。
  - **外掛與其他來源（managed、local、專案、使用者）：** 命令與參數相同就算重複，不看 `env`，只啟動其他來源的；其他來源的那一個被停用時外掛的照常啟動。
  - **遠端：** 只比網址，不看標頭。
  - 同名但命令不同 → 兩個都啟動。順序為 managed、local、專案、使用者、外掛（依載入順序）。
  - 實測 CC 2.1.357：`docs/architecture/SA-384/design.md` 第 2 節（輸出 `cc-2.1.357/` 的 `dup-*`、`two-plugins-*`）。
- **FR-333-09 政策與停用：** M13～M16 使用與其他來源相同的判定。允許清單（REQ-295）以 `plugin:<外掛>:<伺服器>` 比對名稱。
- **FR-333-10 信任：** 使用者安裝或命令列指定的外掛，與 REQ-311 FR-311-18 相同：互動模式在信任資料夾後才啟動，`-p` 照常。
- **FR-333-11 管理：** `ommd mcp list`、`mcp get`、`/mcp` 列出外掛的伺服器並標示來源；`mcp remove` 回覆須移除或停用外掛，不改檔。顯示的是設定原文，依 REQ-299 FR-299-08。

## 代理
- **FR-333-12 載入與命名：** 依 G1～G4。欄位、執行、工具清單依 REQ-332；優先序低於使用者與專案。`--agent` 不含前綴且多個外掛同名時，回報錯誤並列出完整名稱。
- **FR-333-13 忽略的欄位：** `permissionMode`、`hooks`、`mcpServers`、`initialPrompt` 一律忽略（G5），`plugin validate` 警告。

## 命令
- **FR-333-14 載入與命名：** 依 G6、G7，與技能同列在 REQ-291 的清單。`-p "/demo:about"` 依 REQ-296。同一外掛的技能與命令同名時用技能。

## 內容與驗證
- **FR-333-15 路徑變數：** 外掛技能、命令與代理的內文都代換三個 `CLAUDE_` 變數（REQ-302 FR-302-08）。
- **FR-333-16 `plugin validate`：** 檢查 `.mcp.json`、manifest 的 `mcpServers`、`agents`、`commands`。載入時會被略過的項目為錯誤，exit 1。`Found 0 skill(s)` 改為各元件的數量。
- **FR-333-17 安裝時告知（ommd 自訂）：** 比照 REQ-311 FR-311-20，`plugin install` 與 `update` 列出 MCP 伺服器的名稱與命令或網址，並說明 stdio 伺服器會以使用者權限執行。不增加詢問。`--json` 增加 `mcpServers`、`agents`、`commands` 欄位。

# 非功能需求（NFR）
- NFR-333-01：外掛伺服器與其他伺服器共用連線、逾時與結束處理，會話結束時不留下行程。
- NFR-333-02：單一外掛的伺服器連線失敗，不延遲其他來源的伺服器，也不影響會話啟動。
- NFR-333-03：外掛、伺服器、代理名稱與說明顯示前移除控制字元。

# 驗收條件（AC）
**環境：** 隔離 HOME、stub、記錄參數與環境的本機 MCP 伺服器、假金鑰。

- AC-333-01（FR-01）：外掛含技能、MCP、代理、命令，在對應批次完成前 → stderr 一行警告，列出三種元件與數量；技能可用。
- AC-333-02（FR-02）：只有 `.mcp.json`、只有 `agents/`、只有 `commands/` 的外掛各一 → `--plugin-dir`、`plugin install`、`plugin validate` 都 exit 0。空外掛 → exit 1。
- AC-333-03（FR-03～05）：M1～M3、M6～M8 → 請求中的工具名稱與伺服器的啟動紀錄和表格相同；M6、M7、M7b 有提示。M7b：同一無效項目寫在 manifest 行內 → 外掛的技能與有效伺服器都沒有載入（對照：寫在 `.mcp.json` → 只略過該項）。
- AC-333-04（FR-06、07）：M4、M5 → 參數、工作目錄、環境與表格相同。環境中設定 `OMMD_API_KEY=fake-key` → 伺服器收不到。`args` 的值含空白、`;`、`$(id)` → 原樣成為一個參數。
- AC-333-05（FR-05）：M9、M10 → 結果相同。
- AC-333-06（FR-08）：M11、M12，以及下列各組（啟動次數以伺服器啟動紀錄判定；每組只差一個條件）：
  - 兩個外掛命令、參數、`env` 都相同 → 1 次。對照：只改其中一個的 `env` 值 → 2 次。
  - 使用者設定與外掛命令、參數相同、`env` 不同 → 只啟動使用者的。對照：停用使用者的那一個 → 啟動外掛的。
  - 兩個遠端項目網址相同、標頭不同 → 1 個連線。對照：網址改一個字元 → 2 個。
- AC-333-07（FR-09）：M13～M16 → 伺服器沒有啟動紀錄（寫 `s1` 的那一項除外）。
- AC-333-08（FR-10）：M17 → 啟動。互動模式在未受信任的資料夾，尚未回答時 → 沒有啟動紀錄。
- AC-333-09（FR-11）：`mcp list` 顯示 `plugin:demo:s1`；`mcp remove plugin:demo:s1` → exit 1，外掛檔案不變。
- AC-333-10（FR-12、13）：G1～G5 → 清單、系統提示與權限結果相同；另以 `permissionMode: acceptEdits` 測試，`touch` 仍需要核准。兩個外掛都有 `toppy`，`--agent toppy` → exit 1，列出兩個完整名稱。
- AC-333-11（FR-14、15）：G6、G7 以 `-p` 執行 → 請求中的內文相同；`$ARGUMENTS` 為 `A B`。代理內文的 `${CLAUDE_PLUGIN_ROOT}` 已代換。
- AC-333-12（FR-16）：M7、M8、G3 的外掛 → `plugin validate` exit 1，指出檔案與項目。
- AC-333-13（FR-17）：安裝含 stdio 伺服器的外掛 → 輸出含伺服器名稱與命令；`--json` 有三個欄位。
- AC-333-14（NFR-01、02）：一個伺服器啟動後不回應 → 其他工具可用；會話結束後沒有殘留行程。

# 已裁決（PM 2026-12-24，照建議）
| 編號 | 問題 | 裁決 |
|---|---|---|
| OQ-1 | 升級後，已安裝外掛的 MCP 伺服器會開始執行，是否先取得同意 | 只告知、不詢問，與 REQ-311 OQ-2 的裁決相同。升級後第一次啟動時列出一次將執行的伺服器；必須與第一次執行外掛 MCP 同一版，不得先執行、後告知 |
| OQ-2 | M7 在 `-p` 是否提示 | 是。略過的伺服器寫一行到 stderr，不影響 stdout 與結束碼 |
| OQ-3 | 第 0 批是否先做 | 是。改動小，可先消除無聲失效 |

# 不做
- `.mcpb`／`.dxt`、`channels`、LSP（REQ-186）、monitors（REQ-190）、`bin/`、主題。
- repo 內的外掛與專案層啟用（REQ-311 FR-311-18）。
- 會話中重新載入（REQ-281）。

# 相依與建議
| 批次 | 內容 | 前置 |
|---|---|---|
| 0 | FR-333-01、02 | 無 |
| 1 | MCP：FR-333-03～11、16、17 | 第 0 批、外掛載入（D-092）、REQ-299 |
| 2 | 命令：FR-333-14、15 | 第 0 批、REQ-296（SA-318）：AC-333-11 以 `-p` 執行 |
| 3 | 代理：FR-333-12、13 | 第 0 批、REQ-332 第 1 批（SA-381） |

- 建議：第 0 批 P1、S；第 1 批 P1、L；第 2 批 P2、S；第 3 批 P2、S。
