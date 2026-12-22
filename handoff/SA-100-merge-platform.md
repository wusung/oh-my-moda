**Task ID:** SA-100
**PR:** #536 https://github.com/wusung/oh-my-moda/pull/536
**分支：** SA-100-swe-20262061
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-100-swe-20262061
**Head：** ecd79b950d3e1c92253fb79908bf30433759ea6d
**標題：** SA-100 Redo：互動斜線指令 /usage /cost /usage-credits 與 MCP 用量依伺服器歸因
**開立：** task_pr.py 2026-12-21 02:13:59（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-100
分支: SA-100-swe-20262061
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-100-swe-20262061
交接單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-100-swe-20262076.md

git log --oneline main..HEAD:
ecd79b950 SA-100: 修正 CI lint 檢查沒過（module_lint）
7c3bde341 SA-100: 清除 autocompact 測試中的 CLAUDE_CODE_AUTOCOMPACT_WINDOW 環境變數干擾
b497dd14c SA-100: Redo 互動斜線指令 /usage /cost /usage-credits 與 MCP 用量依伺服器歸因

改了哪些檔與原因：
- crates/oh-my-moda-agent/src/commands/usage.rs（改）：內嵌測試（63 行）遷出至 commands/usage/tests.rs，消除 module_lint 新違規；AC-081 測試與行為不變
- crates/oh-my-moda-agent/src/commands/usage/tests.rs（新）：遷出的 usage 單元測試（6 測試皆通過）
- crates/oh-my-moda-agent/src/loop_.rs（改）：MCP 歷史歸因（mcp__{server}__{tool_name}）邏輯移至 loop_/mcp_alias.rs，檔案回到 1189 行基準
- crates/oh-my-moda-agent/src/loop_/mcp_alias.rs（新）：MCP 歷史重寫助手 rename_mcp_history_calls
- crates/oh-my-moda-cli/src/commands/default.rs（改）：-p /usage /cost /usage-credits 本機攔截提取為 intercept_print_usage 助手，run() 286→268
- crates/oh-my-moda-cli/src/interactive.rs（改）：刪 1 行空白，interactive_loop 238→237
- crates/oh-my-moda-cli/src/remote_control.rs（改）：刪 1 行空白，handle_connection 128→127
- scripts/module-baseline.json（改）：loop_.rs 基準 1196→1189（復原；CI 以 --base 比對，基準不得調高）
- docs/notes/swe/SA-100.md（改）：補寫 2026-12-21 swe-20262076 筆記

本次修正與原因：CI job=lint 於 head 7c3bde341 FAIL（run 50656886549），5 項違規；本機 module_lint.py --base 現 MODULE-LINT OK 475，cargo check --workspace --tests 通過，cargo test --workspace --no-fail-fast 僅剩預先存在的環境相關失敗（auth 需 OMMD_AUTH_TOKEN、loop_ 需網路分類器、sa074/auth_status 需憑證網路，均未碰此任務檔，與 d018 PTY 測試本輪已通過）。

驗收條件：AC-081-01～05 與 PR #536 說明一致，本輪僅修 lint 回歸，不變更功能。

不合併、不直接執行 gh；推進器之後會開 review tab 與合併。

**已合入：** PR #536 01285a9145ccf8ca4cb1b1e4e6a5f01010a10977（pr_merge.py）
