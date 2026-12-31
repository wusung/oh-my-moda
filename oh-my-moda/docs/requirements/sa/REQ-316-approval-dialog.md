# REQ-316：核准詢問畫面

**狀態：** A 階段（Esc）已採用（PM，2026-12-23），任務 D-218。B 階段（選單）已採用（PM，2026-12-23，c37e873af），任務 SA-355。
**相關：** REQ-307（要核准的內容，D-184）、REQ-153（權限模型）、REQ-109（`Interrupt` hook）、REQ-285（逐鍵輸入，SA-303）、REQ-286（共用選單元件，SA-304）、REQ-308（排隊訊息）、REQ-313 FR-313-19、REQ-315（樣式）；D-149、D-176、D-180、D-217（中斷後的對話歷史）。

# 功能描述
需要核准時，使用者能以 Esc 取消並中斷回合（A 階段），並以選單選擇核准、不再詢問或拒絕（B 階段）。

# A 階段：詢問時按 Esc 等於拒絕並中斷回合
不依賴 SA-303，不改詢問的文字。

## 實測
〔實〕CC 2.1.357，main 的 ommd（2026-12-23 建置）；隔離 HOME、本機 stub、假金鑰、100x60 終端。

| # | 操作 | CC | ommd |
|---|---|---|---|
| E1 | 詢問時按 Esc | 不執行，回合中斷，回到輸入列；不再送請求 | 印出 `^[`，詢問仍在 |
| E2 | 一次三個呼叫，第一個詢問按 Esc | 其餘兩個不詢問、不執行 | 同 E1 |
| E3 | 核准第一個，第二個詢問按 Esc | 第一個的結果保留；第二、三個不執行 | 同 E1 |
| E4 | 詢問時按 Esc 的 `Interrupt` hook | `source: "user"`、`reason: "permission_denied"`、`via: "terminal"` | 不觸發 |
| E5 | 拒絕（CC 選 `No`；ommd 輸入 `n`） | 與 Esc 相同，中斷回合 | 只拒絕這一個，接著詢問下一個，模型繼續 |
| E6 | 詢問時按 Ctrl+C | 第一次顯示 `ctrl+c again to cancel`，第二次才中斷 | 一次就中斷 |

E5、E6 的差異不在 A 階段處理，見 B 階段。

## 功能需求
- **FR-316-01（Esc）：** 回合進行中的核准詢問等待回答時，按一次 Esc 就結束詢問：該呼叫不執行，同一回合其餘呼叫不詢問也不執行，不再送出請求，回合依現有的 Esc 中斷流程結束，顯示同一則中斷訊息。不需按 Enter。已打的半個答案（例如 `y`）丟棄，不得當成答案，也不得留到下一則訊息。
- **FR-316-02（分辨 Esc）：** 沿用工作中監看 Esc 的判斷（`split_esc`，結尾的 ESC 再等 30 ms）。方向鍵、Alt 組合鍵與貼上標記等以 ESC 開頭的序列不算 Esc，不得中斷，也不得核准。
- **FR-316-03（其餘輸入不變）：** `y`、`yes`、`n`、`no`、無效答案、退格、Ctrl+C、Ctrl+D 的結果與現在相同。詢問結束後終端設定還原，包括答完、Esc、Ctrl+C 與 panic。
- **FR-316-04（D-149）：** 詢問出現之前的輸入仍不得成為答案，照舊保留為草稿。
- **FR-316-05（畫面）：** Esc 之後不得留下 `^[`。
- **FR-316-06（hook）：** `Interrupt` hook 依 REQ-109 FR-109-04「權限提示中按 Ctrl+C」那一列的值觸發一次。執行檔尚未含新格式時，值與工作中按 Esc 相同。
- **FR-316-07（範圍）：** 適用所有在回合中讀一行答案的核准詢問，含分類器失敗後的詢問與終端太小、沒有底部區的情況。回合以外的詢問（例如 `ommd purge`）與非終端輸入不變。

## 驗收條件
共同條件：隔離 HOME、本機 stub、PTY、`default` 模式；命令是在沙盒內建立標記檔的 `touch`，以標記檔判斷有沒有執行。

- **AC-316-01：** 詢問出現後只送 `ESC` 一個位元組：1 秒內出現中斷訊息並回到輸入列；標記檔不存在；畫面沒有 `^[`；之後 3 秒內 stub 沒有收到新請求。
- **AC-316-02：** 一次三個呼叫，在第一個按 Esc：只出現過一次詢問，三個標記檔都不存在。另測核准第一個、在第二個按 Esc：只有第一個標記檔存在。
- **AC-316-03：** 打 `y`（不按 Enter）再按 Esc：沒有執行。接著輸入 `next` 並送出：stub 收到的使用者訊息正好是 `next`，不含 `y` 與控制字元。
- **AC-316-04：** 詢問時按 ↑、↓、Alt+x，並測 `ESC` 與 `[A` 相隔 10 ms 送達：每次詢問都還在，沒有執行，回合沒有中斷。之後可正常拒絕。
- **AC-316-05：** 詢問出現之前先打 `y`，出現後按 Esc：沒有執行，`y` 仍在輸入列。
- **AC-316-06：** `y`、`n`、`yn` 加退格、無效答案、Ctrl+C、Ctrl+D 各測一次：結果與修改前相同。每種（含 Esc）結束 ommd 後，終端設定與啟動前相同。
- **AC-316-07：** 設定 `Interrupt` 與 `Stop` hook 後按 Esc：`Interrupt` 執行一次，值符合 FR-316-06；`Stop` 不因這次中斷執行。
- **AC-316-08：** 在 18 欄 8 列的終端重做 AC-316-01。

## 可行性與做法建議
可行，改動集中在 `oh-my-moda-ui/src/stdin_gate/prompt.rs`：
- 詢問期間監看器已讓出 stdin，讀取端每 20 ms 檢查取消；收到 Esc 時呼叫現有的 `report_esc()` 並放棄讀取，`EscWatch::pressed()` 就會讓回合中斷。
- 讀不到 Esc 只因終端在整行模式。把 `VEOL` 設為 ESC，核心就會在按下 Esc 時立即交出資料，回顯與退格仍由核心處理。已用 PTY 驗證：單獨 Esc、`n` 後 Esc 都立即收到；方向鍵的後半段 `[A` 可在 30 ms 內分辨；`y`、退格與換行照常。暫時改用逐字模式也可以，由 lead 決定。
- **須注意的競爭：** 中斷監看每 50 ms 檢查一次。若 Esc 只是回傳「拒絕」，這段時間內可能已詢問下一個呼叫或送出請求。Esc 之後詢問端不得回傳答案，要等回合被中斷（AC-316-01、02）。
- ExitPlanMode、EnterWorktree、ExitWorktree 讀一行時用同一個函式，會一併受惠；ExitPlanMode 的選單另有單獨按 Esc 時要等下一個位元組的問題，屬 D-176。

# B 階段：核准選單

## 實測
〔實〕CC 2.1.357，環境同 A 階段。探針：`/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-355/`。〔文〕為官方文件 permissions。

**畫面**（由上而下：標題、說明、內容、原因、問題、選項、按鍵提示）

| 工具 | 標題與問題 | 選項（依序） |
|---|---|---|
| Bash | `Bash command`；`Do you want to proceed?` | `Yes`；`Yes, and don’t ask again for: mytool x *`；`Yes, and switch to auto mode · …`；`No` |
| Write 新檔 | `Create file`；`Do you want to create n.txt?` | `Yes`；`Yes, and switch to accept edits (…) for this session (shift+tab)`；`No` |
| Edit | `Edit file`；`Do you want to make this edit to f.txt?` | 同 Write |
| Write 到工作目錄外 | 同 Write | 第 2 項另外允許存取該目錄，限本次會話 |
| Write 到 `.claude/` | 同 Write | 第 2 項為本次會話允許編輯專案的 `.claude` 目錄 |
| Read 工作目錄外 | `Read file`；`Do you want to proceed?` | `Yes`；`Yes, allow reading from <目錄> during this session`；`No` |
| WebFetch | `Fetch`；`Do you want to allow Claude to fetch this content?` | `Yes`；`Yes, and don't ask again for example.com`；`No, and tell Claude what to do differently` |
| MCP | `Tool use`；`Do you want to proceed?` | `Yes`；`Yes, and don't ask again for this tool in this project`；`No` |

**按鍵與流程**

| # | 操作 | 結果 |
|---|---|---|
| K1 | ↑、↓、Ctrl+P、Ctrl+N | 移動；到頂、到底會循環 |
| K2 | 數字鍵 | 立即選定，不需 Enter |
| K3 | `9`、`y`、`n`、空白鍵 | 沒有這個選項，不作用（在 Bash 第 2 項上打字例外，見 K6） |
| K4 | 在 `Yes` 按 Tab，輸入文字，Enter | 執行，文字接在工具結果之後成為使用者訊息 |
| K5 | 在 `No` 按 Tab，輸入文字，Enter | 不執行，文字隨拒絕結果送給模型，**回合繼續** |
| K6 | 在 Bash 第 2 項打字、退格 | 直接修改要存的規則；清空後 Enter 只核准這一次，不存規則。多個規則時不能改 |
| K7 | `No` 沒有附文字，或 Esc | 不執行，中斷回合 |
| K8 | Ctrl+C | 第一次提示 `ctrl+c again to cancel`，第二次中斷 |
| K9 | 輸入列已有草稿 | 按鍵都進草稿，選項沒有游標，顯示 `Send or clear your message to answer`；Enter 送出草稿後才能回答；Esc 仍取消，草稿保留 |
| K10 | 草稿剛清空就按 `1` | 顯示 `You can answer in a moment`，這個 `1` 進草稿，沒有核准 |
| K11 | 貼上 `1`，或一次送達 `1 more thing` | 進草稿，沒有核准 |
| K12 | 一次三個 Bash 與兩個 Write | 逐一詢問。選「不再詢問」後，已符合規則的呼叫不再詢問；選切換 accept edits 後，其餘 Write 直接執行 |
| K13 | 40x10、18x8 終端，或縮放視窗 | 選項仍可操作，看不到的部分以 `↑ N more lines` 表示 |
| K14 | 詢問期間 | 不顯示進度列 |
| K15 | `ask` 規則命中 | 顯示 `Rule Bash(mytool *) from user settings says to ask.`，只有 `Yes`、`No` |

**「不再詢問」產生的規則**（Bash；寫入 `.claude/settings.local.json` 的 `permissions.allow`）

| 類別 | 命令 → 規則 |
|---|---|
| 程式加一個子命令 | `mytool sub1 --flag v` → `mytool sub1 *`；`npm run build` → `npm run *`；`npm install` → `npm install *`；`git commit -m …` → `git commit *`；`git push origin main` → `git push *`；`gh pr view 3` → `gh pr *`；`cargo test --all` → `cargo test *`；`make build` → `make build *`；`ssh host cmd` → `ssh host *`；`npx foo bar` → `npx foo *`；`./s.sh a` → `./s.sh a *` |
| 程式加兩個子命令 | `docker compose up -d` → `docker compose up *`；`kubectl get pods` → `kubectl get pods *` |
| 只有程式 | `mytool` → `mytool *`；`python3 …` → `python3 *`；`node …` → `node *`；`curl …` → `curl *`；`mytool *.txt`、`mytool $HOME/x` → `mytool *`；`git -C sub commit` → `git *` |
| 完整命令，不加 `*` | 以 `sh`、`bash`、`env`、`xargs`、`nohup`、`timeout`、`sudo` 開頭 |
| 保留環境變數 | `FOO=bar mytool x` → `FOO=bar mytool x *` |
| 複合命令 | 每個需要核准的子命令各一條，最多 5 條；唯讀的子命令與工作目錄內的 `cd` 不列。外部目錄的 `cd` 存精確規則 `Bash(cd <目錄>)`（不加 `*`），計入 5 條；不存 `Read` 規則。（ommd 自訂，與 CC 差異：CC 不為外部 `cd` 存 Bash 規則；ommd 存 `Bash(cd <目錄>)` 讓該裸 `cd` 可放行，避免每次都詢問，但不開放該目錄的 `Read`，因 `Read` 不影響 `cd` 比對，安全起見。） |
| 不提供「不再詢問」 | 含 `$(…)`、`$FOO`、`eval`、`( … )`、`find -exec` |
| 改為允許存取目錄 | `touch`、`mkdir`、`cp`、`rm`、`sed -i`、重新導向到檔案。不寫入設定檔；對工作目錄內沒有效果，下一個 `touch` 仍會詢問 |

- 寫入位置〔文〕：git 儲存庫根目錄，worktree 對應到主要的 checkout。〔實〕同時把 `**/.claude/settings.local.json` 加入 `~/.config/git/ignore`。
- 寫入失敗時，規則在本次會話有效，並顯示沒有存檔的警告。
- WebFetch 存成 `WebFetch(domain:example.com)`，MCP 存成 `mcp__box__put_item`。
- 未測：子代理的詢問、NotebookEdit、WebSearch、淺色主題。

## 功能需求
**畫面**
- **FR-316-08（結構）：** 核准詢問由標題、內容、原因、問題、選項、按鍵提示組成，標題與問題依上表；文字中的 `Claude` 改為 `the model`。取代 REQ-307 的 `Permission required for:` 首行與 `Allow this action? [y/n]:`。詢問期間不顯示進度列，回答後選項從畫面移除。版面五點（lead 2026-12-23 裁決，PM 採用；文字與縮排照 CC 2.1.357 擷取檔 `r3.txt`）：
  - **位置：** 選單畫在底部區、**緊貼上分隔線、取代進度列**；最後一列是按鍵提示，與上分隔線之間**沒有空白列**。輸入列照常在兩條分隔線之間（草稿用）。排隊區（REQ-308）畫在選單**上方**，不得插在選單與分隔線之間；選單不畫在輸入列的位置。
  - **文字與縮排（照 CC）：** 問題縮排 1 格；游標所在選項為 ` ❯ 1. 文字`，其他選項為 `   2. 文字`；沒有框線。按鍵提示縮排 1 格，B1 為 `esc to cancel`，B3 起為 `tab to amend · esc to cancel`。
  - **進度列與模型重現選單的分辨（ommd 明文，PM 2026-12-23 確認；判讀腳本需要，不加 CC 沒有的標記、與 CC 行為不衝突）：** 底部區（`bottom_bar/layout.rs::compose`）在上分隔線之前**一律輸出一列進度列**，閒置時為空白列；**只有詢問期間沒有這一列**。因此判讀腳本以「按鍵提示列緊貼上分隔線」判定為詢問（blocked），中間有空白列就不算；詢問以外的狀態一律保留進度列（可空白），使模型在對話區逐字重現整個選單、且回合已結束時不會被誤判。
- **FR-316-09（內容不變）：** 要核准的內容、縮排、控制字元處理、省略警告、`↑ N lines above` 與 1,500 行警告全部依 REQ-307、D-180。標題、問題與選項是程式自己的文字，從行首或固定縮排開始；內容不得冒充它們。
- **FR-316-10（選項）：** 依下表。`No` 一律在最後，編號連續。

| 工具 | 第 2 項 | 效果 |
|---|---|---|
| Bash | `Yes, and don't ask again for: <規則>` | 存規則 |
| Write、Edit、NotebookEdit | `Yes, and switch to accept edits for this session (shift+tab)` | 切換模式，限本次會話；詢問中按 Shift+Tab 等於選這一項 |
| 同上，路徑在工作目錄外或受保護（FR-153-26） | 不提供 | ommd 自訂，見 OQ-3 |
| Read 工作目錄外 | `Yes, allow reading from <目錄> during this session` | 限本次會話，不存檔 |
| WebFetch | `Yes, and don't ask again for <主機>` | 存規則 |
| MCP | `Yes, and don't ask again for this tool in this project` | 存規則 |
| 其他工具 | 不提供 | — |

  - Bash 在 auto 模式可用時，`No` 之前加一項 `Yes, and switch to auto mode`：核准這一次並切換，之後的呼叫依 auto 模式判斷。已在 auto 模式或 auto 不可用時不提供。
- **FR-316-11（只能核准一次的情況）：** 下列情況只有 `Yes`、`No`：`ask` 規則命中（顯示規則與來源）；內容有省略（FR-307-08）；分類器失敗後的詢問；關鍵路徑刪除（REQ-289）；沙箱外重試（REQ-073 FR-073-20）；命令含 FR-316-13 無法判斷的部分；`allowManagedPermissionRulesOnly` 使自存規則無效時；Bash 命令會寫入檔案時（OQ-3）。

**存規則**
- **FR-316-12（選項與規則一致）：** 選項文字必須列出將存的每一條規則。存檔的內容與畫面顯示的相同，不得更寬。
- **FR-316-13（Bash 規則的產生）：** 依「不再詢問」表。未列出的程式：第一個引數是一般單字（只含英數、`.`、`_`、`-`，且不以 `-` 開頭）時為「程式＋該單字＋` *`」，否則為「程式＋` *`」。命令替換、變數、`eval`、括號群組、`find -exec`，以及無法解析的語法，不提供「不再詢問」。`$HOME` 例外，視為一般路徑。需要超過 5 條規則時也不提供（ommd 自訂；CC 只存前 5 條，選項看似涵蓋全部）。
  - **外部目錄的 `cd` 只接受絕對路徑與 `$HOME/…`**：相對路徑指到外部目錄、根目錄、家目錄或其上層時，整個選項不提供（同一條規則從其他目錄啟動會指到別的地方；ommd 自訂，與 CC 差異：CC 不為外部 `cd` 存 Bash 規則）。
  - **可能寫入檔案的程式一律不提供**：含 `sed`、`sort`、`uniq`、`xxd`。存下的規則以 `*` 結尾，會放行之後的寫檔用法（例如 `uniq f` 存 `Bash(uniq f *)`，之後 `uniq f out` 就不詢問即寫入 `out`）；ommd 自訂，與 CC 差異：CC 會存這些程式的 `*` 規則，ommd 出於安全考慮不提供。寫入檔案的判斷依程式名稱與命令表（`permission/bash_files/commands.rs`），而非單次引數。
- **FR-316-14（allow 規則的比對，前置）：** 依 REQ-153 FR-153-27～32（D-219）。該項未上線前，不得提供 Bash 的「不再詢問」。
- **FR-316-15（位置）：** 寫入 git 儲存庫根目錄的 `.claude/settings.local.json`；worktree 用主要 checkout，不在 git 內時用工作目錄。讀取與寫入必須是同一個檔案。保留檔案其他欄位，相同規則不重複，先寫暫存檔再改名。檔案原本不是有效 JSON 時不得覆寫。
- **FR-316-16（失敗）：** 寫入失敗時照樣執行這一次，規則在本次會話有效，並顯示檔案路徑與未存檔的警告。
- **FR-316-17（不進版控）：** 新建該檔時，若 git 沒有忽略它，把 `**/.claude/settings.local.json` 加入使用者的全域忽略檔（`core.excludesFile`，未設定時為 `~/.config/git/ignore`）；已存在就不重複加。usage.md 與 changelog 須寫明會修改這個檔案。

**輸入**
- **FR-316-18（按鍵）：** K1、K2、K3。Enter 選定游標所在項目，預設在 `Yes`。`y`、`n` 不作用。
- **FR-316-19（哪些輸入算回答，D-149）：** 只有詢問顯示後、輸入列為空時，單獨送達的按鍵才算。貼上的內容，以及同一次讀到兩個以上可見字元時，全部進草稿。草稿由有變成空之後 500 ms 內的按鍵也不算（時間為 ommd 自訂，CC 未量得）。
- **FR-316-20（有草稿時）：** 依 K9（文字照 CC r3.txt）：選項不顯示游標，按鍵提示改為 `Send or clear your message to answer`、**不顯示** `esc to cancel`，按鍵都編輯草稿。Enter 依 REQ-308 排隊送出草稿，不回答詢問。Esc 仍是取消，草稿保留。REQ-313 FR-313-19 改以本條為準：草稿為 `!` 命令時 Enter 不得執行它，也不得回答詢問。
- **FR-316-21（附加說明）：** `tab to amend` 依 K4、K5。只適用 `Yes` 與 `No`；文字為空時等於沒有附加。說明照原文送給模型，不當成命令執行。
- **FR-316-22（修改規則）：** 只有一條規則時，在 Bash 第 2 項可直接修改規則文字（K6）。存檔前檢查語法，無效時留在詢問並說明原因。清空後 Enter 只核准這一次。
- **FR-316-23（拒絕與 Esc）：** Esc 依 A 階段。選 `No` 且沒有附文字時與 Esc 相同，中斷回合；附文字時只拒絕這一個，回合繼續，其餘呼叫照常詢問（OQ-1）。
- **FR-316-24（Ctrl+C）：** 維持按一次就中斷（ommd 自訂，OQ-2）。
- **FR-316-25（多個詢問）：** 一次只顯示一個。每次回答後，以新的規則與模式重新判斷其餘呼叫，不再需要核准的直接執行。

**終端**
- **FR-316-26（縮放與小終端）：** 終端縮放後重繪，游標與已輸入的文字保留。高度不足時由產品保證仍看得到問題、游標所在選項與按鍵提示（判讀腳本靠這三者判定，看不到即算產品缺陷，lead 2026-12-23 第 4 點）；其他選項可用方向鍵看到。放不下這三者時改用文字詢問（FR-316-27）。視窗縮放時選單須重繪（縮窄當下尚未重畫的瞬間，判讀腳本暫判 working，重畫後恢復）。
- **FR-316-27（退回文字詢問）：** 沒有固定底部區的情況（小於 20 欄或 10 列、讀不到終端大小、`TERM` 未設或為 `dumb`）維持 `Allow this action? [y/n]:`，只有核准與拒絕，Esc 依 A 階段。`n` 的效果與選單的 `No` 相同。詢問途中縮到放不下時改用文字詢問，且不得沿用先前的按鍵當答案。
- **FR-316-28：** 非終端與 `-p` 的行為不變（REQ-043、FR-153-02）。

## 非功能需求
- **NFR-316-01：** 按鍵到畫面更新不超過 100 ms（內容 5,000 行時亦同）。
- **NFR-316-02：** 規則的產生與比對是獨立模組，有不經終端的單元測試；產生與比對使用同一個命令解析器。

## 驗收條件
共同條件：隔離 HOME、本機 stub、`default` 模式、120x40；以標記檔判斷有沒有執行。

- **AC-316-09（畫面）：** Bash、Write、Edit、Read（目錄外）、WebFetch、MCP 各觸發一次：標題、問題、選項符合 FR-316-08、10；詢問期間沒有進度列；回答後畫面沒有選項。REQ-307 的內容與偽裝檢查（AC-307-01～15、18～22）以新的標題與問題文字重跑通過。
- **AC-316-25（版面與模型重現選單，lead 2026-12-23 五點；文字照 r3.txt）：** 完整選單畫面：按鍵提示列**緊貼上分隔線**、取代進度列，問題縮排 1、游標項 ` ❯ 1.`、他項 `   2.`、提示縮排 1（B1 `esc to cancel`）；選項超出畫面顯示 `↑/↓ N more lines`；窄畫面 40x10、18x8；有排隊訊息（排隊區在選單上方）；草稿時提示 `Send or clear your message to answer`、無游標、無 `esc to cancel`。**反例（判讀腳本必測）：** 模型在對話區逐字重現整個選單、回合已結束、進度列為空白列在上分隔線之前 → **不判 blocked**（提示列未緊貼分隔線）。舊 `[y/n]` 文字詢問仍判 blocked。
- **AC-316-10（按鍵）：** K1～K3 逐項：↑ 由第一項到最後一項；`2` 立即選定；`9`、`y`、`n`、空白鍵都沒有執行也沒有拒絕。
- **AC-316-11（規則表）：** 「不再詢問」表每一格各驗一次：選項文字與存檔規則和表格相同，不提供的類別沒有該選項。6 個不同子命令的複合命令也沒有該選項。
- **AC-316-12（規則生效）：** 對 `echo x a` 選「不再詢問」後，`echo x b` 不詢問，`echo y` 詢問；結束後重新啟動，結果相同。從子目錄與 worktree 啟動也相同。
- **AC-316-13（allow 比對）：** allow 為 `Bash(echo x *)`。`echo x a` 後面分別接 `&& touch pwn`、`; touch pwn`、`| tee pwn`、`& touch pwn`、`> pwn`、換行 `touch pwn`，以及 `echo x "$(touch pwn)"`：全部詢問，拒絕後 `pwn` 不存在。`echo x a && echo x b`、`echo x a 2>&1` 不詢問。
- **AC-316-14（寫檔）：** 原檔有其他欄位時全部保留；同一規則選兩次只有一條；原檔為 `{bad` 時內容不變；目錄唯讀時照樣執行、顯示警告，且本次會話不再詢問同一命令。
- **AC-316-15（忽略檔）：** 新建設定檔後 `git status` 看不到它；再存一條規則，忽略檔內只有一行。
- **AC-316-16（只能核准一次）：** FR-316-11 每種情況各驗一次，只有 `Yes`、`No`。
- **AC-316-17（D-149）：** 下列情況都沒有執行，文字都在草稿：詢問前先打 `1`；詢問中貼上 `1`；一次送達 `1 more thing`；草稿清空後 100 ms 內按 `1`。清空 1 秒後按 `1` 則執行。
- **AC-316-18（草稿）：** 有草稿 `abc` 時詢問出現：按 Enter 後 `abc` 排隊、詢問仍在；再按 Enter 才執行，下一個請求含 `abc`。另測 Esc：回合中斷，草稿仍在。草稿為 `!touch pwn` 時按 Enter：`pwn` 不存在。
- **AC-316-19（附加說明）：** `Yes` 附 `also z`：執行，下一個請求在工具結果之後有 `also z`。`No` 附 `use y`：沒有執行，下一個請求含 `use y`，回合繼續。
- **AC-316-20（修改規則）：** 把 `echo x *` 改為 `echo x` 後存檔為 `Bash(echo x)`；清空後 Enter 執行且沒有存檔；改成語法無效的內容時詢問仍在。
- **AC-316-21（多個詢問）：** 重做 K12，詢問次數與執行結果相同。
- **AC-316-22（終端）：** 40x12 與詢問中由 100x40 縮為 40x12 再放大：每個選項都能選到，草稿與說明文字保留。詢問中縮為 18x8：改為 `[y/n]`，沒有自動回答。
- **AC-316-23（切換模式）：** Write 選第 2 項與按 Shift+Tab 各一次：都執行，之後工作目錄內的 Write 不詢問，重新啟動後仍為原本的模式。
- **AC-316-24（拒絕）：** 選 `No`：回合中斷，其餘呼叫沒有詢問也沒有執行，3 秒內沒有新請求；`Interrupt` hook 與 AC-316-07 相同。文字詢問（FR-316-27）輸入 `n` 的結果相同。

## 安全條件對照
| 既有要求 | 條文 |
|---|---|
| D-149：只採用詢問出現後的輸入 | FR-316-19、20；AC-316-17、18 |
| D-180：控制字元與偽裝 | FR-316-09；AC-316-09 |
| D-184：完整顯示，有省略就不得「不再詢問」 | FR-316-09、11；AC-316-09、16 |

## 前置與部署
- **前置任務：** D-219（allow 規則比對，FR-316-14）；D-218（A 階段）；D-198（草稿與排隊）。`select_menu` 已能逐鍵讀取，選單本身不需等 SA-303；附加說明與修改規則需要行內編輯，建議排在 SA-303 之後。
- **部署前置：** 畫面判讀腳本先支援新舊兩種畫面，否則會把等待核准誤判為工作中或閒置。範圍：`scripts/py/ommd_screen.py`、`scripts/lib-roles.sh`、`scripts/ommd-agent-report.sh` 與測試。

| 狀態 | 判斷依據 |
|---|---|
| 舊畫面，等待核准 | 最後一個非空白列以 `Allow this action? [y/n]:` 結尾 |
| 新畫面，等待核准 | `Do you want to …?` 之後有編號選項，且其後有 `esc to cancel` |
| 新畫面，有草稿 | 編號選項之後有 `Send or clear your message to answer`，仍算等待核准 |

- 自動回答的腳本須改送單獨的 `1` 或 Esc，不可再送 `y`、`n`。`tests/acceptance/` 有 16 個檔案比對舊問題文字，須依版本選擇期待值。
- **建議拆分：** B1 選單、草稿與 `Yes`／`No`；B2 「不再詢問」與切換模式；B3 附加說明與修改規則。

## 已裁決（PM，2026-12-23，全部照建議）
- **OQ-1（E5，拒絕後是否中斷）：** **照 CC**：`No` 沒有附文字就中斷回合，附文字則繼續。理由：沒有說明的拒絕，模型只能猜測並再試，造成連續詢問；要讓模型換方法時，附一句話更有效。代價是習慣 `n` 後讓模型繼續的使用者要改用 Tab，須寫進 changelog。與選單同時改變，A 階段的 `n` 不變。REQ-109「回答 `n` 不會結束 turn」屆時一併修訂。
- **OQ-2（Ctrl+C）：** 維持按一次就中斷，與 ommd 工作中的 Ctrl+C 一致。只會多取消一次，不會多執行。
- **OQ-3（存取目錄的選項）：** 不提供（ommd 自訂，比 CC 嚴格）。CC 的這個選項在工作目錄內沒有效果；目錄外的寫入每次詢問較安全。
- **OQ-4（`python3 *`、`node *`、`curl *`）：** 照 CC。這類規則等於允許任意程式碼，但選項會完整顯示規則，使用者也能改窄；auto 模式另有過寬規則的處理（REQ-289）。
- **OQ-5（全域忽略檔）：** 照 CC 寫入（FR-316-17），並寫進 usage.md 與 changelog。

# 變更紀錄
- 2026-12-23：FR-316-08、20、26 補 SA-355 B1 版面五點（lead 裁決，PM 採用；文字與縮排照 CC 2.1.357 擷取檔 r3.txt）：選單緊貼上分隔線取代進度列、問題縮排 1／` ❯ 1.`／`   2.`、提示縮排 1（B1 `esc to cancel`／B3 `tab to amend · esc to cancel`）、草稿時 `Send or clear your message to answer` 無 `esc to cancel`；ommd 明文（PM 確認、判讀腳本需要）：非詢問狀態一律保留進度列（可空白）、詢問期間無進度列，以「提示列緊貼分隔線」分辨模型重現的選單；極矮畫面產品保證問題／游標項／提示可見否則退文字詢問。新增 AC-316-25（含逐字重現反例）。
- 2026-12-23：初版，A 階段（2bf04a6df，PM 採用，D-218）；同日補 B 階段並依 PM 裁決定稿（SA-355）；FR-316-14 改為引用 REQ-153（D-219）。
- 2026-12-29：SA-355 修訂「不再詢問」表與 FR-316-13（lead 裁決，未實測，勿寫成已實測）：「複合命令」一列改為外部目錄的 `cd` 存精確規則 `Bash(cd <目錄>)`（不加 `*`），計入 5 條，不存 `Read` 規則；FR-316-13 補充：外部目錄的 `cd` 只接受絕對路徑與 `$HOME/…`，相對路徑指到外部、根目錄、家目錄與其上層不提供；可能寫入檔案的程式（含 `sed`、`sort`、`uniq`、`xxd`）一律不提供，因存下的規則以 `*` 結尾會放行之後的寫檔用法。第 1、3 點為 ommd 自訂，與 Claude Code 的差異及理由已在「不再詢問」表與 FR-316-13 註明（安全）。
