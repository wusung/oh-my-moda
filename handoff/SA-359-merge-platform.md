**Task ID:** SA-359
**PR:** #965 https://github.com/wusung/oh-my-moda/pull/965
**分支：** SA-359-swe-20262600
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-359-swe-20262600
**Head：** c623056435dc725e942bdf8d0df40c4a9c2bfe65
**標題：** SA-359: MCP 背景連線與連線重試（批次 2a）
**開立：** task_pr.py 2026-12-29 13:31:19（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-359（High，v0.12.0）批次 2a
標題：MCP 背景連線、首次連線重試、探索重試
分支：SA-359-swe-20262600
worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-359-swe-20262600/oh-my-moda
交接單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-359-swe-20262600.md

git log --oneline main..HEAD：
c62305643 SA-359: 更正筆記 AC-5、AC-8 已修正並通過
c7090b4b5 Merge branch 'main' into SA-359-swe-20262600
c7f3441f3 SA-359: AC 8 測試寫法修正，typed 參數不含前綴連字號
f148857ed SA-359: 等待輸入時背景訊息印在對話區
0f86ccc9c SA-359: 筆記標記批次 2a 已做與未做
1cd7c2693 SA-359: 子代理認得仍在連線中的 MCP 伺服器
5bd46bc10 SA-359: AC 7 代理工具警告與 AC 8 輸入途中失敗測試
b671b1943 SA-359: 補 AC-7 過濾與 AC-8 輸入中失敗訊息測試
0b5ea3172 SA-359: 結束時不重複關閉 MCP 伺服器的 stdin
2164defc6 SA-359: 補 AC-4 輸入列出現時間量測測試
83b760f3d SA-359: 重寫 AC 5、AC 6 測試
0f745a19c SA-359: 修 AC-5 重試測試，tools/list 503 才進入等待重試
fb3332931 SA-359: 補 AC-5 結束不等待與 AC-6 並行連線測試
b9fea0e1c SA-359: 補強 AC-319-15、16 的測試
7c0e2de9d SA-359: CLI 修正 AC-2 與補 --permission-prompt-tool 測試（sa359_mcp_background）
62d89934e SA-359: 筆記標記 2a 已完成項目（NFR-319-01 與 AC-319-15 stdio pty 測試已補）
6163df2c7 SA-359: CLI 補 NFR-319-01 與 AC-319-15 stdio pty 測試（sa359_mcp_background）
468c5787e SA-359: mcp 探索重試的 404 會重新初始化並重送一次（sa359_mcp_retry 斷言修正）
df606690a SA-359: 文件（v0.12.0 起的 MCP 背景連線與重試；批次 2a 已做與未做）
fb2e18f73 SA-359: 必須等的伺服器逾時時印一行；sa305 與 d207 測試預期調整（lead 1144290ce 審查）
1144290ce SA-359: -p 晚到伺服器測試改為可驗證的斷言（lead 退回 f4b27f645）
0141dd09b SA-359: 自動壓縮時 MCP instructions 的整合測試
2198cea8f Merge branch 'main' into SA-359-swe-20262600
0b3df83e6 SA-359: 除錯紀錄回歸修正與 lead 指定的測試調整
f4b27f645 SA-359: -p 晚到伺服器的等待與後續請求的整合測試（AC-319-16）
d9f73eb34 SA-359: MCP instructions 晚到（FR-319-18）與 lead 審查三點
643e949c3 SA-359: MCP 背景連線與等待方式（FR-319-18）
f9a434a42 SA-359: resources/list 重試測試的 stub 補上成功回應
6f975320e SA-359: --mcp-config 來源標記與 catalog 逐台更新
8d4975def SA-359: 重試原因與探索重試範圍（lead 審查 806a5a6a1）
806a5a6a1 SA-359: MCP HTTP 首次連線與探索重試（mcp crate）

改了哪些檔與原因：
- crates/oh-my-moda-mcp/src/retry.rs：新增 Cause/Policy/Transient，4 次嘗試、Retry-After，initialize 逾時重試，4xx 不重試。
- crates/oh-my-moda-mcp/src/pool.rs：connect_one 使用 entry().or_insert()（第一次連上時為準），背景工作不持有強參照。
- crates/oh-my-moda-mcp/src/child_registry.rs：shutdown_all 用 dup2(/dev/null, fd) 取代直接 close，新增 is_exiting()，避免重複關閉 stdin abort。
- crates/oh-my-moda-mcp/src/lib.rs：匯出 is_exiting。
- crates/oh-my-moda-agent/src/tool/mcp/catalog.rs：逐台更新（set_server 回傳問題清單，鎖外印出）；結束中時不印 failed to start；is_exiting() 短路。
- crates/oh-my-moda-agent/src/subagent/tool_filter.rs：新增 apply_with(agent, mcp)，子代理傳入父會話 McpSession，已設定伺服器的 MCP 工具不警告。
- crates/oh-my-moda-agent/src/tool/agent.rs、agent.rs：委派時傳入 parent_mcp 到 apply_with。
- crates/oh-my-moda-cli/src/bottom_bar/live.rs：等待輸入時背景訊息先回到對話區再印，之後把游標放回輸入列。
- crates/oh-my-moda-cli/src/startup.rs：--mcp-config/--permission-prompt-tool 伺服器逾時印一行 MCP server startup timed out。
- crates/oh-my-moda-cli/tests/it/sa359_mcp_background.rs：AC 1、2、4、7、8 的整合測試。
- crates/oh-my-moda-cli/tests/it/sa359_mcp_exit_parallel.rs：新檔，AC 5、6 結束不等待與並行連線測試。
- crates/oh-my-moda-cli/tests/it/sa359_mcp_compact.rs：自動壓縮時 instructions 的整合測試。
- crates/oh-my-moda-cli/tests/it/sa351_support/mod.rs：新增 interactive_extra 與 Pty wait_exit。
- crates/oh-my-moda-cli/tests/it/main.rs：登記 sa359_mcp_exit_parallel。
- crates/oh-my-moda-cli/tests/fixtures/sa305_mcp_server.py：補 STUB_PID_FILE、STUB_WAIT_FILE、STUB_HOLD。
- docs/notes/swe/SA-359.md：標記批次 2a 已做／未做。
- docs/usage.md：v0.12.0 起的 MCP 背景連線、-p 等待時間、重試、未連上資源工具段落。

驗收條件（AC 10 各組，合併後 HEAD 已通過）：
- cli sa359_mcp_：39 passed、0 failed（run 52456418027）
- cli d198_：26 passed、0 failed（run 52455381609）
- cli sa210_：26 passed、0 failed（run 52455716904）
- agent --lib subagent：71 passed、0 failed（run 52453607079）
- agent d292_：2 passed、0 failed（run 52456777340）
- mcp crate 全部：82 passed、0 failed（run 52451128546）
- cli sa351_：13 passed、0 failed（run 52449661736）
- cli sa305_：17 passed、0 failed（run 52449910088）

未做（留給 2b）：FR-319-21～23、OAuth、/mcp 狀態顯示。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #965 ea5bdccc11e063c502627f8b02ed28d49ad8b95c（pr_merge.py）
