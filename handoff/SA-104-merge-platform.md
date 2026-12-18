**Task ID:** SA-104
**PR:** #333 https://github.com/wusung/oh-my-moda/pull/333
**分支：** SA-104-swe-20261726
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-104-swe-20261726
**Head：** b816edef2cde020c7d23ade9904dc946c90a30eb
**標題：** SA-104 背景會話管理頂層子命令 agents/attach/logs/stop/kill/rm/respawn
**開立：** task_pr.py 2026-12-18 20:44:06（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-104
Branch: SA-104-swe-20261726
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-104-swe-20261726/oh-my-moda
交接單：/home/ubuntu/Workspace/oh-my-moda-wt/SA-104-swe-20261726/oh-my-moda/handoff/SA-104-swe-20261726.md（本分支已刪除舊 handoff；規格詳 REQ-104-background-session-commands.md）

Commits (main..HEAD):
b816edef2 SA-104: 實作背景會話管理頂層子命令 agents/attach/logs/stop/kill/rm/respawn

改動與原因：
- crates/oh-my-moda-cli/src/args.rs：新增 Commands::Agents / Attach / Logs / Stop / Kill / Respawn / Rm（字母序插入，未檔尾附加）。
- crates/oh-my-moda-cli/src/app.rs：run_command 新增 7 個頂層子命令分派。
- crates/oh-my-moda-cli/src/commands/mod.rs：註冊 7 個子命令模組（字母序）。
- 新增 commands/agents.rs attach.rs logs.rs stop.rs kill.rs rm.rs respawn.rs：導入只做分派，領域邏輯複用既有 commands::background 的 BackgroundSessionStore（REQ-062 持久化存放區），不重複邏輯。
- 新增 tests/agents.rs：8 筆整合測試（ommd agents 空存放區；attach/logs/stop/kill/rm/respawn 對缺失會話回報 "not found" 並結束非零；respawn 無會話時回報 "No background sessions to respawn"；--help 曝光全部子命令）。

驗收條件（REQ-104）：
- AC-104-01 `ommd agents`：列出背景會話（id、名稱、狀態…），exit 0。
- AC-104-02/03/04/05/06：attach/logs/stop/kill/rm/respawn 對指定不存在會話回傳明確錯誤並結束非零（NFR-104-02）；respawn 未指定 id 時處理最後一個會話。
- Claude Code 對齊：等同 `claude agents`/`attach`/`logs`/`stop|kill`/`rm`/`respawn`。

驗證結果：
- cargo check --workspace --tests：無 error，無新增 warning。
- cargo test --workspace --no-fail-fast：所有目標通過（sa201_paste_collapse 為此沙箱的間歇性 pty 抖動，單獨執行通過，與本次改動無關）。
- 新增 tests/agents.rs：8/8 通過。
