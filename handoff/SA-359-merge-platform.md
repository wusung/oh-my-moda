**Task ID:** SA-359
**PR:** #972 https://github.com/wusung/oh-my-moda/pull/972
**分支：** SA-359-swe-20262609
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-359-swe-20262609
**Head：** aaaff23390d37bf807d4a437a5ea81f6f038b67c
**標題：** MCP 推送通知、回應接續與斷線重連
**開立：** task_pr.py 2026-12-29 17:31:01（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-359 批次 2b（REQ-319 FR-319-21／22／23、AC-319-18／19／20）：oh-my-moda-mcp HTTP 傳輸層

Task ID: SA-359
分支：SA-359-swe-20262609
worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-359-swe-20262609/oh-my-moda
交接單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-359-swe-20262609.md

改了哪些檔與原因：
- crates/oh-my-moda-mcp/src/http/resume.rs：新增，回應串流中斷時以 GET + Last-Event-ID 接續，不重送 tools/call（FR-319-22、AC-319-19）。
- crates/oh-my-moda-mcp/src/http/push.rs：新增，初始化後開 GET 推送串流接收 list_changed，405 只寫 debug log 停止（FR-319-21、AC-319-18）。
- crates/oh-my-moda-mcp/src/http/reconnect.rs：新增，伺服器停掉後背景重連最多 5 次（FR-319-23、AC-319-20）。
- crates/oh-my-moda-mcp/src/{client,http,pool,transport}.rs：單一連線狀態 Arc<Reconnect>，connect 與推送共用同一份；shutdown/Drop 中止重連。
- crates/oh-my-moda-mcp/src/http/{sse,response}.rs、http/reconnect/tests.rs：id/retry 規則、空 id 視為沒有 id、唯一 id 即接續。
- crates/oh-my-moda-mcp/tests/it/{main,sa359_stream_stub,sa359_mcp_reconnect,sa359_mcp_push,sa359_mcp_resume}.rs：#1～#13 測試。
- crates/oh-my-moda-cli/tests/it/{main,sa359_mcp_stream,sa359_mcp_http}.rs：CLI 整合測試（推送 list_changed 後下一個模型請求含新工具，含對照組；GET 405 時 stderr 無警告；伺服器中途停掉時會話繼續、結束碼 0）。
- docs/usage.md：v0.12.0 節「MCP 推送通知、回應接續與斷線重連」。
- docs/notes/swe/SA-359.md：檔尾追記 2b 已做。

驗收條件（全部通過）：
- mcp sa359_：81 passed；--lib http：28 passed
- cli sa359_：43 passed；sa305_：17 passed；sa351_：13 passed（迴歸）
- module_lint：OK 1276；本機 cargo check：QUICK PASS

不在範圍：OAuth、`type: "sse"`、`/mcp` 狀態顯示、stdio 重連。

測試結果（GitHub run 編號）：
- oh-my-moda-mcp sa359_ → run 52484347623，test result: ok. 81 passed; 0 failed
- oh-my-moda-mcp --lib http → run 52484624511，test result: ok. 28 passed; 0 failed
- oh-my-moda-cli sa359_ → run 52489328537，test result: ok. 43 passed; 0 failed
- oh-my-moda-cli sa305_ → run 52489683142，17 passed
- oh-my-moda-cli sa351_ → run 52489970714，13 passed

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #972 a4cf79ad6666a9bd50e15e4611f0feff2e71a901（pr_merge.py）
