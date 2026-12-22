# 功能說明
`claude agents`、`attach`、`logs`、`stop`、`rm`、`respawn` 子命令組，用於管理由 `--background` 啟動的背景會話（background sessions）：列出、連接、檢視輸出、停止、移除與重啟。背景會話會在終端之外持續執行，並可在之後重新接回。

# Claude Code 行為（來源）
基於 `claude --help` 的 Commands 節（原文）：
- `agents [options]`：Manage background agents。
- `attach <id|name>`：Open a background session in this terminal. `<id>` is the short id that `claude --bg` prints and `claude agents` lists. Part of the session name works too。
- `logs <id|name>`：Print a background session's recent terminal output。
- `rm <id>`：If it's safe, remove a background session from the list and delete its worktree. Its conversation is kept: `claude --resume` lists it. Works on sessions that have already exited。
- `respawn [options] [id]`：Restart a background session, or all of them with `--all`, so it runs the current Claude Code version。
- `stop|kill <id>`：Stop a background session. Its conversation is kept: `claude attach <id>` opens it again, `claude --resume` works once it is stopped。

配套旗標：`--bg, --background`：Start the session in the background and return immediately. Prints the id that `claude attach`, `logs`, `stop` and `rm` take; `claude agents` lists them.

上述 `claude --help` 輸出即為本需求之行為來源{: .claude-help}。

# 使用者故事
作為開發者，我希望能啟動一個不佔用終端的背景會話來執行長時間任務（建置、批次修改、監控），之後能列出目前有哪些背景會話、接回終端繼續操作、查看其最近輸出、停止不需要的會話、刪除已結束的會話條目，或將所有背景會話重啟至最新版本，而不必一開始就決定要看哪個。

# 功能需求 (FR)
- FR-062-01：`ommd agents`（或等效子命令）必須列出所有背景會話，至少包含：session ID、名稱（若有）、狀態（D-120 前為 running／exited／stopped；之後依 REQ-036 FR-036-13）、建立時間與工作目錄。
- FR-062-02：`ommd attach <id|name>` 必須將終端接到指定背景會話（D-120 起，行程仍在時連到同一個行程，見 REQ-036 FR-036-14）；`<id>` 接受 `ommd --bg` 印出的短 ID（格式見 REQ-036 FR-036-04），亦接受會話名稱的前綴。
- FR-062-03：`ommd logs <id|name>` 必須輸出該背景會話最近的終端輸出，不改變會話執行狀態。
- FR-062-04：`ommd stop <id>`（別名 `kill`）必須停止指定背景會話；停止後其對話記錄必須保留，且可用 `ommd attach <id>` 或 `ommd --resume <id>` 重新開啟。
- FR-062-05：`ommd rm <id>` 必須僅在安全時移除背景會話（刪除會話條目與其 worktree）；對話記錄必須保留且仍可經 `--resume` 列出。「安全」條件與 `--discard-unpushed`／`--force-remove-worktree` 以 REQ-283（SA-301）為正本（PM 2026-12-20 裁決）。
- FR-062-06：`ommd respawn [id]` 必須以當前版本重啟指定背景會話；`--all` 時重啟所有行程仍在執行的背景會話（含 D-120 的 `idle`、`waiting`），已停止或已結束的不啟動、不更動。單獨指定 `<id>` 時，執行中與已停止的都可重啟。`--all` 與 `<id>` 同時給時報錯，結束碼 2。沒有執行中的會話時，印出 `No running background sessions to respawn`，結束碼 0（ommd 自訂）。以 `-p` 建立的舊紀錄依 REQ-036 FR-036-08；信任判定依 REQ-293 FR-293-17。
- FR-062-07：所有子命令在找不到指定 `<id|name>` 時，必須輸出明確錯誤訊息並以非零退出碼結束。

# 非功能需求 (NFR)
- NFR-062-01：`agents` 列出會話的延遲不得超過 500ms。
- NFR-062-02：`attach`／`stop`／`rm`／`respawn` 等破壞性或狀態變更操作，必須避免誤刪使用者資料：`rm` 僅在會話已結束或可安全終止時執行，否則報錯。
- NFR-062-03：錯誤訊息必須可機器解析（例如 `Error: background session "<id>" not found`）。

# 驗收條件（可測試）
- AC-062-01：stub 延遲 30 秒，以 `ommd --bg "hello"` 啟動背景會話後（`--bg` 不能與 `-p` 併用，見 REQ-036 FR-036-03），執行 `ommd agents`，輸出包含該會話的 ID 與 running 狀態，退出碼 0。
- AC-062-02：執行 `ommd logs <id>`，輸出與該背景會話終端輸出一致，且會話仍在執行。
- AC-062-03：執行 `ommd stop <id>` 後，`ommd agents` 顯示該會話狀態為 stopped；再執行 `ommd attach <id>` 可重新接回，退出碼 0。
- AC-062-04：對已結束的會話執行 `ommd rm <id>`，`ommd agents` 不再列出該會話；`ommd --resume <id>` 仍可列出並恢復其對話。
- AC-062-05：兩個執行中、一個已停止的背景會話，執行 `ommd respawn --all` → 結束碼 0，前兩者換成新的行程並以當前 `ommd --version` 版本執行；已停止者的狀態與紀錄不變。只剩已停止者時再執行 → 印出沒有執行中的會話，結束碼 0。`ommd respawn --all <id>` → 結束碼 2，沒有會話被重啟。
- AC-062-06：`ommd attach nonexistent-id` 輸出錯誤訊息並以非零退出碼結束。

# 相依
- 背景啟動（`--background`／`--bg`，正本為 REQ-036-background）
- 會話持久化與 `--resume` 機制（見 REQ-010-session-resume）
- 會話命名（`--name`，見 REQ-056-session-name）供 `attach <name>` 使用

# 建議里程碑
M2 — 背景會話生命週期管理，建議於 `--background` 基本能力完成後實作

# 開放問題
- `rm` 的「安全」判定條件為何（僅限已 stopped 的會話？或會先嘗試 stop？）？——已裁決（PM 2026-12-20）：以 REQ-283 為正本。
- `respawn` 時會話的對話上下文如何處理（保留完整歷史 vs 重新開始）？
- `agents` 是否需要 JSON 輸出格式（`--output-format json`）以利腳本化？

# 變更紀錄
- 2026-12-22（D-127）：FR-062-06、AC-062-05 的 `--all` 改為只重啟執行中的會話。依據：官方文件 agent-view「`claude respawn --all`：Restart running sessions」、「`claude respawn <id>`：Restart a session, running or stopped」。CLI `--help` 的「all of them」較籠統，以前者為準。
- 2026-12-22（D-120）：FR-062-01 狀態與 FR-062-02 接回改為引用 REQ-036。
- 2026-12-22（D-118）：AC-062-01 改用 `ommd --bg "<prompt>"`；FR-062-02、FR-062-06 加引用 REQ-036、REQ-293。
- 2026-12-20：FR-062-05 加引用 REQ-283（rm 安全條件正本，PM 裁決 REQ-283 OQ-1）；開放問題「rm 安全判定」標已裁決。
