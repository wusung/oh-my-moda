# CLI 旗標／子命令與 docs/usage.md 覆蓋盤點

基準：main 1b85b05f6；完整清單見 cov-cli-inventory.tsv。原始碼路徑相對 oh-my-moda/crates/oh-my-moda-cli/src/。行號以現行 docs/usage.md 為準；插入時由後往前處理，避免行號位移。
版本：本節 (A) 的旗標與子命令經 `git show v0.11.0-rc.3` 查證皆已存在，不需標「v0.12.0 起」。

## (A) 缺漏

每項格式：錨點（插在該行之後）、原文、新增文字。

### A1 `-v`／`-V`（args.rs，version 欄位）
錨點 7
> `ommd --version` 顯示目前使用的版本。v0.11.0 起的格式是 `0.11.0-rc.1 (oh my jet)`，v0.10.0 以前（含）是 `oh-my-moda-cli 0.10.0`；解析版本的腳本請一併修改（REBRAND-oh-my-jet-1）。

新增：`-v` 與 `-V` 是 `--version` 的短旗標。

### A2 `--ide`（args.rs:178；commands/default.rs、ide.rs）
錨點 629
> - `--vscode-insiders`：啟用內建編輯器功能（需搭配適當的設定）。

新增：`--ide` 會偵測 PATH 上的 IDE（先 `code`，再 `jetbrains`）並嘗試開啟目前目錄，然後印出文字後結束，不送模型請求；預設關閉。搭配 `-p` 時須有位置參數，否則結束碼 2。

### A3 `--task <TASK_ID>`（args.rs，task；app.rs:180、470）
錨點 541
> - `--session-id <uuid> --pr <PR>`：為該會話標記 PR。`<PR>` 可為數字、`#123` 或 PR URL（如 `https://github.com/<owner>/<repo>/pull/123`），寫入時正規化為數字。`--pr` 必須搭配 `--session-id`。

新增：`--task <任務ID>` 把會話綁定到指定任務，搭配 `--session-id` 或 `--fork-session` 使用；預設依目前目錄推得。與目前 worktree 的任務不符時拒絕沿用會話（結束碼 2）。

### A4 `--prompt-suggestions <true|false>`（args.rs:239）
錨點 633
> ommd 新增 `--list-models` 選項，允許使用者列出當前配置端點提供的所有可用模型 ID，每行一個，然後退出。

新增：`--prompt-suggestions <true|false>`（預設 `true`）目前可接受但沒有任何作用。

### A5 `-w`（`--worktree` 短旗標）
錨點 2763（標題）
> ### worktree 存取隔離工具（對應 SA-213）

新增：`-w [名稱]` 是 `--worktree [名稱]` 的短旗標；省略名稱時自動產生。

### A6 `--remote-control-session-name-prefix <PREFIX>`（args.rs；app.rs:278-295）
錨點 2328（併見 B9）
> 支援透過前置字元連接遠端控制伺服器，讓 ommd 能與遠端端點進行協作與控制。設定環境變數並指定伺服器位址後即可建立連線。

新增：`--remote-control-session-name-prefix <前置字元>` 用於自動命名遠端控制會話，名稱為 `<前置字元><Unix 秒>-<8 碼亂數>`。只在 `--remote-control` 不帶名稱且沒有 `--name` 時生效（預設名稱 `default`）；限 1～64 個英數字、`-`、`_`、`.`。

### A7 `--tmux`（args.rs:305；app.rs:666 起）
錨點 2436
> （對應 SA-074）

新增：`--tmux`（預設關閉）會建立或附加 tmux 工作階段 `ommd-session`。ommd 本身不在該工作階段內執行；離開 tmux 後，ommd 在原終端機繼續。

### A8 `--dry-run`（頂層；args.rs:309）
錨點 2436（接在 A7 之後）
> （對應 SA-074）

新增：頂層 `--dry-run` 目前可接受但沒有作用，MCP 伺服器仍會照常執行。`purge --dry-run` 與 `import --dry-run` 不受影響。

### A9 `instance` 子命令群組（args/instance.rs；commands/instance.rs、instance.rs）
錨點 1066（另起小節）
> （對應 SA-220）

新增：`ommd instance list|start <label>|stop <pane_id>|restart <pane_id>|logs <pane_id>` 管理 Herdr 上的代理實例，輸出 JSON。需要 `herdr` 與工作區 `wD`，屬多代理開發環境用途；`logs` 讀最近 50 行。

### A10 `subagent` 子命令群組（args/subagent.rs；commands/subagent/）
錨點 1066
> （對應 SA-220）

新增：`ommd subagent create --agent <類型> [--isolation none|worktree|remote] [--agents <JSON 或檔案>] [--agents-file]`、`list`、`status <uuid>`、`terminate <uuid>`、`send <uuid> <訊息>`。`--isolation` 預設 `none`。子代理只存在該次執行的記憶體，另一次執行的 `list`、`status` 看不到。

### A11 `background` 子命令群組（commands/background/mod.rs:26-77）
錨點 2493
> （對應 SA-082）

新增：`ommd background agents|attach|logs|stop|kill|rm <id>` 與 `ommd background respawn [id] [--all]` 與同名頂層命令行為相同。

### A12 `usage-credits` CLI 子命令（commands/usage.rs:210-217）
錨點 3203
> - `/usage-credits` 只能在互動模式使用；`-p` 顯示不可用（v0.12.0 起，尚未出版）。

新增：shell 中的 `ommd usage-credits` 只印出固定說明，請使用者改在互動模式執行 `/usage-credits`；不發網路請求。

### A13 `mcp add`／`add-json` 旗標（commands/mcp/mod.rs:36-85）
錨點 1072
> - `mcp add <name> <command> [args...]`：註冊新 MCP 伺服器；`--client-secret` 經 `resolve_client_secret` 依序以 CLI、`MCP_CLIENT_SECRET` 環境變數、互動提示取得；非互動且未提供時明確報錯，client_secret 絕不寫入設定檔或日誌（NFR-066-01）。

新增：`mcp add` 另接受 `--transport stdio|sse|http`（預設 `stdio`）、`-s/--scope local|user|project`（預設 `local`）、`--env KEY=value` 與 `--header "K: V"`（皆可重複）、`--client-id`、`--callback-port <埠>`。`mcp add-json` 接受 `-s/--scope`（預設 `local`）與 `--client-secret`。

### A14 `mcp add-from-claude-desktop`、`mcp logout`、`mcp serve` 旗標（commands/mcp/mod.rs:86-134；serve.rs）
錨點 1082
> - `mcp serve`：啟動 TCP JSON-RPC 接聽，供 MCP Client 連接。

新增：`mcp serve` 監聽 `127.0.0.1:3456`（`MCP_SERVE_PORT` 可改），接受 `--debug`、`--verbose`；目前只回應 `initialize`。`mcp add-from-claude-desktop [-s <scope>]` 從 Claude Desktop 匯入伺服器（僅 Mac 與 WSL，scope 預設 `local`）；`mcp logout <name>` 清除該伺服器儲存的 OAuth 憑證。

### A15 `plugin enable`、`list --verbose`、`remove` 別名、`uninstall --purge`、`install --force`、`update --force`（args/plugin.rs）
錨點 690
> - `ommd plugin uninstall <name>`：移除外掛註冊，並同步刪除 `~/.claude/skills/<plugin>/` 技能目錄。

新增：`ommd plugin remove` 是 `uninstall` 的別名；`--purge` 為相容保留，清除範圍相同。`ommd plugin enable <名稱>` 重新啟用已停用的外掛；`plugin list --verbose` 另列安裝時間。`install --force` 重新安裝；`update --force` 可接受。

注意：`update --force` 的實際效果未追查，若要寫效果請先查 commands/plugin/update.rs。

### A16 `plugin marketplace search|info`（args/marketplace.rs；commands/plugin/marketplace.rs）
錨點 695
> - `ommd plugin eval`、`test`、`configure`、`restore-set-aside`、`tag`：尚未支援。v0.11.0 起一律以結束碼 1 結束，並在 stderr 說明（D-263）。要檢查外掛內容請用 `ommd plugin validate`。

新增：`ommd plugin marketplace search <關鍵字> [--limit <N>]`（預設 10）與 `marketplace info <名稱>` 尚未實作，只印出說明文字，結束碼 0。

### A17 `forward-subagent --task-id`
錨點 2982
> - `--metadata` 的 `forward_to` 可為 `stdout`（輸出直接印出）或 `file`（需同時給 `file_path`，否則報錯）；其他值報錯。

新增：`--task-id <ID>` 為選填的追蹤用任務 ID，預設不帶。

### A18 `agent-prompt --task-id`、`--metadata`（commands/args/agent_prompt.rs）
錨點 2918
> `ommd agent-prompt <代理> <提示詞>` 向特定代理發送提示詞，支援 `--json` 旗標列出所有已註冊代理類型及其 system prompt。

新增：`agent-prompt` 另接受選填的 `--task-id <ID>`（追蹤用）與 `--metadata <JSON>`，預設不帶。

### 次要（已順帶提及，缺格式說明；可不處理）
- `--file <file_id:相對路徑>`（可重複；startup.rs）：自模型端點 `/files/<id>/content` 下載；絕對路徑或含 `..` 時報錯。現僅見 447、4391、4426。
- `statusline clear|remove`（同 `delete`）、`vim --enable|--disable`（僅本會話；功能本身無作用）、`auth login --email/--sso/--console`（僅 2562 提及）。
- `--paste-cache-dir`：SKIP（SA-201 段落）。

### SKIP（進行中任務段落，未提任何修改）
637（SA-063）、946／964／2751（SA-396、SA-201）、3156（SA-116）、3565（SA-127）、3658～3968（SA-346）、2782／4347（D-275）、5304（SA-384）。SA-187、SA-366、D-247、D-254、D-346 在 usage.md 查無以代號標示的段落。

## (B) 說明有、程式沒有（或不符）

### B1 1074 `mcp add --web <name>`
> - `mcp add --web <name>`：透過 `register_claude_ai_connector` 註冊 Claude AI connector；401/403 時明確回報未登入 claude.ai 或非付費方案。

證據：mcp/mod.rs:41 `command_or_url: String` 為必填。建議：改為 `mcp add --web <name> <URL>`。

### B2 1073、2574 `mcp add-json <json>`
> - `mcp add-json <json>`：以 JSON 字串批次註冊 MCP 伺服器，複用同一 `resolve_client_secret` 邏輯。

> `ommd mcp add <name> <command> [args...]` 註冊新 MCP 伺服器；`mcp add-json <json>` 以 JSON 字串批次註冊 MCP 伺服器，複用同一認證解析邏輯。

證據：mcp/mod.rs AddJson 有 `name`、`json` 兩個必填位置參數。建議：改為 `mcp add-json <name> <json|->`，「批次註冊」改為「註冊單一伺服器」（「-」表示讀 stdin）。

### B3 2303、2305 `checkpoint`
> - `ommd checkpoint create`：建立當前會話的檢查點快照（檔案狀態與對話歷史），寫入檢查點存放區。最多保留 100 個檢查點，超過時依清理週期移除最舊；同一檔案的首份快照會被保留，不會被回收（FR-074-06）。

> - `ommd checkpoint get <id>`：取得指定檢查點的詳情與快照內容。

證據：commands/checkpoint.rs:32-51 只有 `create <NAME> --file <FILE>`、`list`、`restore <UUID>`；create 只快照指定的一個檔案，沒有對話歷史，也沒有 `get`。建議：2303 改為 `ommd checkpoint create <名稱> --file <檔案>`：建立該檔案的快照；2305 改為 `ommd checkpoint restore <uuid>`：將快照內容還原到原路徑。

### B4 2316～2319 `todo`
> - `ommd todo create <標題>`：新增待辦，預設狀態為 Pending（FR-241-01）。
> - `ommd todo list`：列出所有待辦，顯示狀態與建立時間（FR-241-02）。
> - `ommd todo mark_complete <id>`：將指定待辦標記為 Completed（FR-241-03）。
> - `ommd todo remove <id>`：刪除指定待辦。

證據：commands/todo.rs:100-136 全部以旗標傳值，子命令名為 `mark-complete`（clap 由 `MarkComplete` 轉 kebab-case）；print_list 不顯示建立時間。建議：
- `ommd todo create --session-id <uuid> --content <文字>`
- `ommd todo list --session-id <uuid>`：列出編號、狀態與內容
- `ommd todo mark-complete --session-id <uuid> --id <編號>`
- `ommd todo remove --session-id <uuid> --id <編號>`

### B5 3397、3404 `ommd recap --session-id <uuid>`
> - `ommd recap --session-id <uuid>`：輸出單行摘要，長度不超過 400 字元，讀取失敗靜默降級（NFR-092-01）。

證據：args.rs `session_id` 是頂層旗標且非 `global`，放在子命令之後會被 clap 拒絕；dispatch.rs:96 讀的是 `args.session_id`。建議：兩處改為 `ommd --session-id <uuid> recap`。

### B6 3030 「在 shell 執行 `ommd context`」
> - 輸出包含目前模型的 context window 大小與剩餘 token 數。v0.12.0 起使用模型端點回報的大小，切換模型後改用新模型的；端點還沒有回報時（例如送出第一則訊息之前，或在 shell 執行 `ommd context`）以 128,000 計算，並註明「視窗大小為假設值：端點尚未回報」。之前的版本固定以 128,000 計算。

證據：args.rs:437 `mode: String` 必填。建議：改為「在 shell 執行 `ommd context all`」。

### B7 3272（及 3269 起的段落）`ommd install` 預設
> ommd install          # 安裝 latest（預設 target）

證據：commands/install.rs:112 `default_value = "stable"`。建議：改為 `ommd install          # 安裝 stable（預設 target）`；3273 可保留。

### B8 243 `--teleport`
> 載入指定的會話（需先透過 `ommd --teleport` 建立新會話或環境變數 `OMMD_TELEPORT_KEY` 驗證）。此功能用於在終端機間傳遞會話狀態。

證據：app.rs:615 起只恢復既有會話（不帶值取最近一個；帶值接受 ID 或名稱），不建立新會話；`OMMD_TELEPORT_KEY` 在 crates/ 全庫查無。建議：改為「`--teleport [會話 ID 或名稱]` 恢復既有會話並進入傳送模式；省略值時恢復最近的會話，找不到時以錯誤結束。」

### B9 2328 遠端控制前置字元
> 支援透過前置字元連接遠端控制伺服器，讓 ommd 能與遠端端點進行協作與控制。設定環境變數並指定伺服器位址後即可建立連線。

證據：前置字元只用於產生 `--remote-control` 伺服器的會話名稱（app.rs:278-295），不是「連接伺服器」的方式。建議：以 A6 的文字取代本行。

### B10 629 `--vscode-insiders`
> - `--vscode-insiders`：啟用內建編輯器功能（需搭配適當的設定）。

證據：commands/default.rs:272、editor/mod.rs:9 直接開啟終端機內的內建編輯器，第一個位置參數為檔案路徑；editor/ 未讀任何設定，也不啟動 VS Code Insiders。建議：改為「`--vscode-insiders [檔案]`：在終端機開啟內建文字編輯器（不啟動 VS Code Insiders），需要終端機。」

### B11 2477 `--startup-download`
> `--startup-download` 啟動時下載必要檔案，內建重試機制與 SHA256 驗證，確保檔案完整性與可用性。

證據：startup.rs:10、108-150 只下載固定的 `rust-logo-512x512.png`（www.rust-lang.org）到 `~/.ommd/startup/`，最多 3 次、比對 SHA256，之後結束。建議：照實寫，並註明「目前沒有實際用途」。另建議交 lead 判斷是否移除。

### B12 406～408 `--device-code-flow`（併見 C1）
> ### --device-code-flow 啟用 device code flow 認證模式

證據：oh-my-moda-agent/src/device_code_flow.rs:100-103、239-245。建議：改為「只有 managed 設定 `inferenceIdpOidc` 時執行真正的裝置碼流程。**未設定時只是模擬：印出固定網址與代碼，5 秒後顯示成功，實際沒有登入。**」

## (C) --help 與實際行為不符

| # | 位置 | --help 宣稱 | 實際與依據 |
|---|---|---|---|
| C1 | args.rs:57 `--device-code-flow` | 啟用 device code flow 認證 | 無 `inferenceIdpOidc` 時假裝認證成功（device_code_flow.rs:239-245）。建議列缺陷 |
| C2 | args.rs:239 `--prompt-suggestions` | 開關提示建議 | `agent.prompt_suggestions` 只被寫入，全庫無讀取 |
| C3 | args.rs:309 `--dry-run` | 模擬 MCP 執行、不實際跑命令 | 頂層 `args.dry_run` 全庫無讀取，仍實際執行。建議列缺陷 |
| C4 | args.rs:305 `--tmux` | 用 tmux 管理會話 | 只跑 `tmux new-session -A -s ommd-session`，結束後在原終端機繼續（app.rs:666 起） |
| C5 | args.rs:222 `--chrome` | 可用時預設開啟 Chrome UI | `chrome_enabled()` 無呼叫端，沒有 Chrome 整合（usage 1670 節已註明） |
| C6 | args.rs:62 `--startup-download` | 下載啟動所需檔案 | 只下載 Rust logo 圖檔（startup.rs:10） |
| C7 | args.rs:246 `--agent` | 找不到時退回 `default` | 主會話路徑找不到時 exit 1（session_agent.rs resolve；usage 6449 同）。`subagent` 子命令路徑仍會退回（agent.rs:371-379） |
| C8 | args.rs:435-437 `context` | `all` 為選填 | MODE 必填 |
| C9 | args.rs:482 `todo` | `mark_complete` | 實際為 `mark-complete` |
| C10 | args/plugin.rs:65 `uninstall --purge` | 移除所有相關資料 | 有無此旗標清除範圍相同，只差訊息（uninstall.rs:53-70） |
| C11 | args/marketplace.rs:3、12 | 搜尋／顯示外掛詳情 | stub，只印「In a full implementation…」 |
| C12 | args/help.rs:115 | `--print <value>` 將於 0.3.0 移除 | 版本已超過 0.3.0，仍接受（main.rs preprocess_print_argv；main.rs 警告字串同樣寫 0.3.0） |
