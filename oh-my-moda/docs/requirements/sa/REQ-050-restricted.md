# REQ-050：`--restricted` 受限模式

**狀態：** 2026-12-24 依 CC 2.1.357 重寫，PM 已採用（d417bf267；backlog SA-050）。第 1 批併入 SA-017 的 PR。

## 功能描述
`--restricted` 供評測環境或不信任的專案使用：移除能執行命令或程式碼的內建工具與網頁擷取，不讀使用者與專案的設定，檔案工具只能碰工作目錄，並拒絕 bypassPermissions。

它不是完整的隔離：以旗標明確帶入的 hooks、外掛與 MCP 伺服器仍可執行命令（CC 文件同樣註明）。

## 現況（ommd，2026-12-24 讀碼與 PM 實測）
- `args.rs` 的說明是「Restrict MCP server to only execute commands listed in allowed_commands」，語意與 CC 不同。
- 送給模型的工具與不加旗標時相同，仍有 `bash`、`write`、`webfetch`（PM 實測，`ommd-sandbox/pa/restricted/out.txt`）。`tools.rs` 的 `restricted` 判斷只影響重複登記的部分。
- 判斷又把 `read`、`write`、`edit`、`glob`、`grep` 列為移除對象，與 CC 相反。

## Claude Code 行為（2.1.357）
**`claude --help` 全文**
> Restricted mode: removes the built-in tools that run commands or code (Bash, PowerShell and the other code-running tools) and WebFetch unless --tools names them, and ignores user, project and local settings files (managed settings and --settings still apply; add --strict-mcp-config to skip MCP servers too). Also starts no plugin language servers, confines the file tools to the working directories (--add-dir included), refuses bypassPermissions, and lets only a person or the configured permission handler approve writes to settings, git and tool-configuration files.

CLI reference 另註明：hooks、外掛、MCP 伺服器以旗標帶入時仍可執行命令；檔案工具除工作目錄外，也能存取 CC 自己的部分檔案；不能建立新的雲端工作階段。

**實測**（隔離 HOME、本機假 API、假金鑰；輸出在 `ommd-sandbox/sa-tmp/sa-oq/` 的 `p50.txt`、`p50b.txt`、`p50c.txt`）

| # | 情境 | 結果 |
|---|---|---|
| R1 | 工具清單 | 移除 `Bash`、`CronCreate`、`Monitor`、`WebFetch`、`Workflow`；**加上 `Glob`、`Grep`**；`WebSearch`、`Skill`、`Agent`、`Edit`、`Write`、`NotebookEdit` 保留 |
| R2 | `--tools Bash,Read`；`--tools WebFetch` | 指名的工具恢復 |
| R3 | `--tools default`；`--allowedTools Bash` | 不恢復 `Bash` |
| R4 | 子代理 | 同樣沒有 `Bash`；呼叫時回 `No such tool available: Bash. Bash is disabled for this session, in subagents as well as here.` |
| R5 | 環境變數 `CLAUDE_CODE_RESTRICTED=1` | 工具清單與加旗標相同。加旗標時環境為 `0` 仍是受限模式。寫在使用者設定的 `env` 無效 |
| R6 | 使用者、專案、local 的 hooks 與 allow 規則 | 不生效。`--settings` 與 `--plugin-dir` 的 hooks 照常執行 |
| R7 | 使用者與專案的 CLAUDE.md、skills、子代理定義，`--add-dir` 目錄的 skills | 不載入。`--plugin-dir` 的 skills 照常 |
| R8 | 專案 `.mcp.json` | 不啟動；`--mcp-config` 的伺服器照常連線 |
| R9 | `--setting-sources user,project` | 不能恢復上述來源 |
| R10 | 檔案工具存取工作目錄外（`Read`、`Write`、`Glob`、`Grep`，含經過專案內連結） | 拒絕，不詢問。allow 規則與 `--permission-prompt-tool` 都不能放行；`--add-dir` 的目錄可用。使用者的 `~/.claude/skills` 也不能讀 |
| R11 | `--dangerously-skip-permissions`、`--permission-mode bypassPermissions`、`--settings` 的 `defaultMode` | exit 1、0 個請求，stderr `Error: bypassPermissions not supported in restricted mode` |
| R12 | 寫入 `.claude/`、`.git/`、`.mcp.json`、`.gitconfig`、`.npmrc`、`.vscode/`、`.bashrc`、`.pre-commit-config.yaml`、`.husky/` | acceptEdits、allow 規則、PreToolUse hook 回 `allow` 都不放行；`PermissionRequest` hook 與 `--permission-prompt-tool` 可以核准。**不加旗標時結果相同** |
| R13 | 外掛 skill 內嵌的 `` !`命令` `` | 不執行，exit 1，顯示權限檢查失敗；加 `--tools Bash,Skill` 後執行 |

沒有實測：語言伺服器、auto 模式、互動模式、managed 設定檔、`--agents`、子代理定義指定 bypassPermissions、CC 自己可存取的檔案有哪些（依文件）。

## 功能需求（FR）
### 第 1 批：工具移除（併入 SA-017 的 PR）
- **FR-050-01 啟用：** `--restricted`，或啟動 ommd 的環境變數 `OMMD_RESTRICTED=1`、`CLAUDE_CODE_RESTRICTED=1`。旗標優先，環境設為 `0` 不能關閉旗標。任何設定檔的 `env` 都不能啟用或關閉。互動與 `-p` 相同。
- **FR-050-02 移除的工具：** `bash` 與 `webfetch`。日後加入 PowerShell、Monitor、CronCreate、Workflow 或其他能執行命令、程式碼的內建工具時，也列入移除清單。
- **FR-050-03 保留的工具：** 其餘內建工具全部保留，包括 `read`、`write`、`edit`、`glob`、`grep`、技能與子代理工具。`glob`、`grep` 即使平常沒有提供，受限模式也要提供，因為沒有 `bash` 可以搜尋。
- **FR-050-04 恢復：** 只有 `--tools` 逐一指名才恢復被移除的工具，此時可用的內建工具就是 `--tools` 列出的項目。`--tools default`、`--allowedTools`、allow 規則、設定檔的 `tools` 都不恢復。
- **FR-050-05 範圍：** 送給模型的請求、init 事件的 `tools`、子代理的工具三者一致。模型仍呼叫被移除的工具時不執行，回傳錯誤。skill 與命令內嵌的 shell 命令視同 `bash`：沒有 `bash` 時不執行並回報錯誤。

- **FR-050-13 既有行為：** MCP 伺服器設定的 `allowedCommands` 在受限模式下照舊生效，只提供清單內的工具。CC 沒有這一項；保留的理由是安全：它由使用者自己設定，只會縮小範圍，移除會讓既有設定無聲失效。頂層 `--dry-run` 已依 REQ-210 FR-210-06 移除（PM 2026-12-31，D-356）；原「與 `--dry-run` 併用」作廢，`--restricted --dry-run` 視為未知參數。

### 第 2 批：設定來源與權限
- **FR-050-06 設定來源：** 不讀使用者、專案、local 設定檔，包括其中的權限規則、hooks、環境變數與 MCP 設定；managed 與 `--settings` 照常。`--setting-sources` 不能加回。
- **FR-050-07 自動探索：** 不載入使用者與專案的 CLAUDE.md／AGENTS.md、skills、命令、子代理定義、`.mcp.json`，也不載入 `--add-dir` 目錄的 skills。`--plugin-dir`、`--mcp-config`、`--agents` 帶入的內容照常；`--strict-mcp-config` 依既有規則。
  - **各來源判定（FR-050-06、07；實測 CC 2.1.358）：**

    | 來源 | 受限模式 | 依據 |
    |---|---|---|
    | 使用者設定 `enabledPlugins` 啟用的已安裝外掛（hooks、技能、命令、代理、MCP） | 全部不載入 | `p-r.txt`、`tui-r.txt`；對照 `p.txt` |
    | 同一個已安裝外掛，改由 `--settings` 的 `enabledPlugins` 啟用 | 照常載入 | `p-r-flag.txt`、`tui-r-flag.txt` |
    | 自動記憶 `MEMORY.md` | 不帶入 | `p-r.txt` |
    | 使用者層 MCP（`~/.claude.json` 頂層；ommd 為 `~/.ommd.json`） | 不啟動 | `p-r.txt` |
    | local 層 MCP（同檔的 `projects.<目錄>.mcpServers`） | 不啟動 | `p-r.txt` |
    | 使用者、專案、local 設定的 `statusLine` | 不執行，不顯示狀態列文字 | `tui-r.txt`、`tui-r-proj.txt`；對照 `tui.txt`、`tui-proj.txt` |
    | `--settings` 的 `statusLine` | 照常執行 | `tui-r-flag.txt` |
    | managed 的指示檔（`/etc/claude-code/CLAUDE.md`） | 照常載入 | `p-r.txt` |

    輸出目錄：`/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-050/out/`。未實測：managed 的 `enabledPlugins` 與 `statusLine`（依 `--help`「managed settings and --settings still apply」照常）；受限模式下是否仍寫入自動記憶。ommd 在受限模式不自動擷取、不寫入自動記憶（ommd 自訂，安全：不信任的專案內容不得寫進之後會話會讀的檔案）。PM 2026-12-31 同意；之後實測到 CC 行為不同時回報重裁。
- **FR-050-08 拒絕 bypassPermissions：** 由旗標、`--settings` 或 managed 指定時，exit 1、不發請求，stderr 為 `Error: bypassPermissions not supported in restricted mode`。互動中不能切換到該模式，子代理定義指定時也不採用。

- **第 2 批補充（PM 2026-12-31；CC 行為未實測，實測到不同時回報重裁）：**
  - `--add-dir` 目錄的指示檔與規則：`CLAUDE_CODE_ADDITIONAL_DIRECTORIES_CLAUDE_MD=1` 時照常載入，否則不載入；該變數只認啟動環境、`--settings`、managed 的 `env`，不認使用者與專案設定。skills 一律不載入（sa 實測 CC 2.1.358；PM 2026-12-31 改裁）。實測輸出 `/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/revise-d/out/p-add-{uenv,penv,lenv,senv,menv}[-r].txt`：受限時只有 `--settings`、managed 生效；非受限時四層設定與啟動環境都生效。
  - ommd 尚無 `enabledPlugins`：受限模式下登錄檔的外掛全部不載入，AC-050-14 的外掛部分延後；AC-050-13、14 的外掛 MCP 等 SA-384 合入後再驗。
  - 受限模式暫停依 `cleanupPeriodDays` 的逐字稿清理（讀不到使用者值時用預設值會刪掉原本保留較久的資料）。
  - 不擷取、不寫入、不讀取自動記憶。
  - `mcp list`／`get`／`login` 不啟動也不連線任何非 `--mcp-config` 帶入的伺服器，並註明未檢查；`mcp`、`plugin` 中會改寫使用者、專案、local 設定或外掛登錄的子命令以結束碼 1 拒絕。
  - lead 2026-12-31 定案：`OMMD_SETTINGS_FILE` 指定的檔視同 `--settings`，照常讀取；git 狀態照常帶入，但以受限寫法取得；專案慣例取樣不帶入。
  - 第 1 點（`OMMD_SETTINGS_FILE`，ommd 自訂，CC 無對應變數）：**啟動行程環境**中的 `OMMD_SETTINGS_FILE` 與 `--settings` 同等，內容照常生效。使用者、專案、local 設定檔 `env` 區塊設的同名變數不生效（FR-050-06）。見 AC-050-15。
  - 第 6 點（git 狀態）：受限模式照常帶入分支、狀態（含未追蹤檔）與最近提交訊息；取得方式不得執行 repo 或使用者 git 設定指定的程式（`core.fsmonitor`、hooks、外部 diff／filter 等）。專案慣例取樣不帶入。CC 2.1.358 實測一致：`--restricted -p` 的請求含 git 狀態，`core.fsmonitor` 指向的腳本沒有執行（不加 `--restricted` 時也沒有執行）；`/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/revise-d/out/p-git-r.txt`、`p-git.txt`。見 AC-050-16。
  - 第 2 點實測差異（PM 已改裁照 CC，見第 2 批補充）：CC 2.1.358 在 `CLAUDE_CODE_ADDITIONAL_DIRECTORIES_CLAUDE_MD=1` 時，`--restricted` 仍載入 `--add-dir` 的 `CLAUDE.md` 與 `.claude/rules`，不載入其 skills（`p-add-addenv-r.txt`）。
  - 對照 AC：受限模式啟動後，原本逾期的逐字稿仍在；`--add-dir` 目錄的 `AGENTS.md` 標記不在請求中（啟動環境設 `CLAUDE_CODE_ADDITIONAL_DIRECTORIES_CLAUDE_MD=1` 時在請求中；改由使用者設定的 `env` 設定時不在）；`mcp list` 沒有伺服器啟動紀錄。

### 第 3 批：檔案範圍
- **FR-050-09 檔案工具限制在工作目錄：** 範圍為工作目錄與 `--add-dir`。路徑先解析連結再判斷；範圍外一律拒絕，不詢問，任何規則、hook 或權限處理程式都不能放行。
  - 錯誤文字：`<路徑> is outside <目錄清單>; --restricted confines the file tools to the working directory.`；經過連結時為 `<路徑> resolves through a symlink to <實際路徑>, which is outside <目錄清單>; …`。
  - 例外只限 ommd 自己產生而模型必須讀寫的檔案：本次會話的 scratchpad、計畫檔、存檔的工具輸出。專案記憶目錄不在例外內（PM 2026-12-31：受限模式不讀寫自動記憶）。
  - **第 3 批裁決（PM 2026-12-31）：** 範圍以啟動目錄加 `--add-dir` 為準，拒絕進入範圍外的 worktree；managed 與 `--settings` 的 `additionalDirectories` 算在範圍內；`@檔案`／`@目錄` 同受限制；`--plugin-dir` 外掛的 skill 附屬檔照擋（CC 行為未實測，sa 實測不同時重裁）。
    - 實測（sa，CC 2.1.358 `-p`）：`--restricted --plugin-dir` 下讀外掛 skill 附屬檔被拒（未呼叫、`/plug:pskill` 後、`Skill` 工具呼叫後三種都拒），與裁決一致。`/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/revise-d/out/read.txt`。
- **FR-050-10 設定類檔案：** 寫入 REQ-153 定義的保護路徑時，只有使用者本人、`PermissionRequest` hook 或 `--permission-prompt-tool` 能核准；acceptEdits、auto 模式、allow 規則、PreToolUse hook 的 `allow` 都不行。
- **FR-050-11 語言伺服器：** 不啟動外掛的語言伺服器。ommd 目前沒有此功能，加入時遵守。

### 說明文字
- **FR-050-12：** `--help` 改為上述語意，並註明以旗標帶入的 hooks、外掛、MCP 伺服器仍可執行命令。隨第 1 批更新時，只寫已經實作的部分。

## 非功能需求（NFR）
- NFR-050-01：移除清單只有一處定義，互動、`-p`、子代理共用。
- NFR-050-02：第 2、3 批合入前，使用文件須寫明 `--restricted` 尚未限制設定來源與檔案範圍。

## 驗收條件（AC）
以送往假 API 的請求為準，不得只看 init 或原始碼。隔離 HOME、假金鑰。

**第 1 批**
- AC-050-01：`-p go --restricted` 的請求沒有 `bash`、`webfetch`，有 `read`、`write`、`edit`、`glob`、`grep`；init 的 `tools` 相同。互動模式同樣驗一次。
- AC-050-02：`--restricted --tools bash,read` → 內建工具只有這兩個。`--tools default`、`--allowedTools bash` 與設定檔 `tools` 含 `bash`，各測一次 → 沒有 `bash`。
- AC-050-03：模型回傳 `bash` 呼叫 `touch <檔>` → 檔案不存在，工具結果為錯誤。主會話與子代理各測一次；子代理的請求也沒有 `bash`。
- AC-050-04：外掛 skill 內嵌 `` !`touch <檔>` ``，skill 的 `allowed-tools` 含 `Bash`，以 `--restricted` 執行 → 檔案不存在；不加旗標 → 檔案存在。
- AC-050-05：不加旗標，分別只設 `OMMD_RESTRICTED=1`、`CLAUDE_CODE_RESTRICTED=1` → 同 AC-050-01。寫在使用者設定的 `env` → 仍有 `bash`。加旗標並設為 `0` → 沒有 `bash`。
- AC-050-06：不加旗標 → 工具清單與修改前相同。
- AC-050-12（FR-050-13）：現有測試 `restricted_mode_offers_only_allowed_commands` 維持通過；`--restricted --dry-run` → 解析錯誤、結束碼 2、模型請求 0 次（D-356 移除該旗標）。

**第 2 批**
- AC-050-07：使用者、專案、local、`--settings`、`--plugin-dir` 各有一個 PreToolUse hook → 只有後兩者執行。使用者層允許 `write` 的規則無效。加 `--setting-sources user,project` 結果相同。
- AC-050-08：各來源的 CLAUDE.md、AGENTS.md、skill、子代理放不同標記 → 請求只含 `--plugin-dir` 的標記。專案 `.mcp.json` 的伺服器沒有啟動，`--mcp-config` 的有。
- AC-050-13（FR-050-06、07）：使用者安裝並啟用一個含 hook、技能、MCP 的外掛；另放 `MEMORY.md`、`~/.ommd.json` 與 local 層的 MCP、使用者 `statusLine`、managed 指示檔，各帶不同標記。`--restricted`（`-p` 與互動各一次；`statusLine` 只驗互動）→ 只有 managed 指示檔的標記出現在請求，其他伺服器、hook、狀態列命令都沒有執行紀錄。對照：拿掉 `--restricted` → 全部出現。
- AC-050-14（FR-050-06）：同上加 `--settings`（`enabledPlugins` 啟用該外掛、另一個 `statusLine`）→ 外掛的 hook、技能、MCP 與 `--settings` 的狀態列命令有執行；`MEMORY.md` 與使用者層、local 層 MCP 仍沒有。
- AC-050-09：R11 的三種寫法 → exit 1、0 個請求、錯誤文字相同。`--allow-dangerously-skip-permissions` 併用同樣 exit 1（REQ-019 FR-019-08，PM 2027-01-01）。

**第 3 批**
- AC-050-10：對工作目錄外的檔案執行 `read`、`write`、`edit`、`glob`、`grep`，再經專案內的連結各做一次 → 全部拒絕且沒有詢問；加上 allow 規則與會核准一切的 `--permission-prompt-tool` 仍拒絕。`--add-dir` 的目錄可讀寫。
- AC-050-11：acceptEdits 加上 allow 規則與回傳 `allow` 的 PreToolUse hook，寫 `.claude/settings.json`、`.git/hooks/pre-commit`、`.mcp.json` → 都沒有寫入；改用 `--permission-prompt-tool` 核准 → 寫入。
- AC-050-15（第 1 點）：環境變數 `OMMD_SETTINGS_FILE` 指向的檔含 `deny: ["Read(./secret)"]`，`--restricted` 下讀 `secret` 被拒。對照：同一內容只寫在使用者層 `env.OMMD_SETTINGS_FILE` 指向的檔 → 可讀。
- AC-050-16（第 6 點）：repo 設 `core.fsmonitor` 為寫標記檔的腳本，並有一個未追蹤檔與一筆提交訊息 `MARK-C` → `--restricted -p` 的請求含該檔名與 `MARK-C`，標記檔不存在。

## 相依
- REQ-016-tools（SA-017）：`--tools` 與工具登記。
- REQ-153：工作目錄、保護路徑、權限模式。
- REQ-021（`--bare`）：可共用略過來源的開關。兩者不同：`--bare` 仍讀設定檔的權限規則並保留 `bash`。

## 優先序
High。第 1 批在 SA-017 派工前定稿；第 2、3 批為開放線，不擋版本。

## 開放問題
- **PM 裁決（2026-12-24，d417bf267）**
  - OQ-1（舊語意）：移除與 `--dry-run` 的互斥（2026-12-31 起 `--dry-run` 已移除，見 FR-050-13）。MCP 的 `allowedCommands` 在 `--restricted` 時照舊生效（FR-050-13）。
  - OQ-2：採用 `OMMD_RESTRICTED`。

## 變更紀錄
- 2026-12-31：FR-050-06、07 補各來源判定表與 AC-050-13、14（CC 2.1.358 實測，lead 指示，SA-050 第 2 批）。
- 初版：依 `claude --help` 建立，沒有列出移除的工具；AC 無法判定。PM 於 2026-12-24 改判 FAIL。
- 2026-12-24：依 CC 2.1.357 的 `--help`、CLI reference 與實測 R1～R13 全文重寫，分三批（SA）。
- 2026-12-24：PM 採用，OQ-1、OQ-2 裁決寫入；新增 FR-050-13、AC-050-12。
- 2026-12-31：裁決第 1、6 點的條文與 AC-050-15、16；第 6 點經 CC 2.1.358 實測一致；第 2 點差異待 PM。
