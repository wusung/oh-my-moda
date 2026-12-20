**Task ID:** SA-100
**PR:** #536 https://github.com/wusung/oh-my-moda/pull/536
**分支：** SA-100-swe-20262061
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-100-swe-20262061
**Head：** 7c3bde3419e3d0c4d14e2b77431b7701ba2cc6f9
**標題：** SA-100 Redo：互動斜線指令 /usage /cost /usage-credits 與 MCP 用量依伺服器歸因
**開立：** task_pr.py 2026-12-21 01:29:04（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-100
分支: SA-100-swe-20262061
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-100-swe-20262061
交接單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-100-swe-20262061.md
git log --oneline main..HEAD:
b497dd14c SA-100: Redo 互動斜線指令 /usage /cost /usage-credits 與 MCP 用量依伺服器歸因

改了哪些檔與原因：
- crates/oh-my-moda-agent/src/commands/usage.rs（新）：純顯示邏輯（Session 區塊、modelPricing 費率、Prompt cache、usage-credits），供 slash handler 與 CLI 子命令共用（REQ-081）
- crates/oh-my-moda-agent/src/commands/mod.rs（新）：註冊 commands 模組
- crates/oh-my-moda-agent/src/lib.rs：pub mod commands
- crates/oh-my-moda-agent/src/slash_commands.rs：互動 /usage /cost /usage-credits 攜帶 active_session，讀取目前會話本機歷史顯示用量；/clear 後歸零（AC-081-01/05）
- crates/oh-my-moda-agent/src/loop_.rs：MCP 工具在歷史檔記為 mcp__{server}__{tool_name}，讓 breakdown 能依伺服器歸因（AC-081-04）
- crates/oh-my-moda-cli/src/commands/default.rs：非互動 -p "/usage" / "/cost" / "/usage-credits" 在本機攔截，不送任何網路請求（AC-081-05）
- crates/oh-my-moda-cli/src/interactive.rs：SlashCommandHandler::new 傳入 active_session
- crates/oh-my-moda-cli/src/remote_control.rs：同步更新 new() 參數
- crates/oh-my-moda-agent/tests/sa203_redo_plan_toggle.rs：同步更新 new() 參數
- docs/notes/swe/SA-100.md：補寫 2026-12-20 swe-20262061 Redo 筆記

逐條對應退回原因的修正：
- AC-081-01：互動 /usage 斜線指令現已實作，顯示非零花費、模型名稱與 token 分解；/clear 後同一會話歸零（共用 omod usage 計算）。
- AC-081-04：MCP 用量依伺服器歸因：歷史記為 mcp__{server}__{tool_name}，breakdown 依 server 計算 share，>=10% 才列出；d/w 視窗切換正常。
- AC-081-05：非互動 -p "/usage-credits" 在本機攔截，不送任何網路請求，與子命令 -p usage-credits 行為一致。（AC-081-02/03 已由前輪通過，不重做，見 backlog。）

驗收條件：
- AC-081-01 OK（互動 /usage）
- AC-081-02 OK（前輪已通過，modelPricing 0.5 折顯示 configured rates）
- AC-081-03 OK（前輪已通過，429 Last-known 快照）
- AC-081-04 OK（MCP 依伺服器歸因，d/w 切換）
- AC-081-05 OK（/cost 與 /usage 相同；-p "/usage-credits" 不發網路請求）

本機驗證：cargo check --workspace --tests 通過；cargo test --workspace --no-fail-fast 僅 3 個與本任務無關的預先失敗（auth 需環境變數 OMMD_AUTH_TOKEN、loop_::test_permission_checking 需網路 classifier、sa074_run_loop/plugin::install 需網路），非本任務回歸。

不合併、不直接執行 gh；推進器之後會開 review tab 與合併。
