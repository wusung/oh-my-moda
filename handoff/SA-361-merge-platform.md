**Task ID:** SA-361
**PR:** #1216 https://github.com/wusung/oh-my-moda/pull/1216
**分支：** SA-361-swe-20262985
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-361-swe-20262985
**Head：** 0534559073f2256c9a6200444e75072922526ab6
**標題：** headersHelper 欄位、來源標記與執行器：修 CI（health 測試未隨新欄位與參數更新），重推 PR #1216
**開立：** task_pr.py 2027-01-02 00:19:00（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-361
分支: SA-361-swe-20262985
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-361-swe-20262985
派工單: /home/ubuntu/Workspace/oh-my-moda-wt/SA-361-swe-20262985/handoff/SA-361-lead.md
規格: /home/ubuntu/Workspace/oh-my-moda/handoff/SPEC-next2-20261231-triage.md 第 5 項
條文: /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-396-mcp-headers-helper.md

git log --oneline main..HEAD:
0534559073 SA-361: headersHelper 執行器改走 sensitive_tokio_command，修 D-280 command_guard CI 失敗
8353cd199e SA-361: 修 CI：health 測試未隨 McpServer::new source 參數與 headers_helper 欄位更新
09cffb88df SA-361: 還原 handoff/，task PR 不得改動交接單；補寫 swe-20262994 筆記
9d95993781 SA-361: Commit 1 回覆寫入 handoff
1c2fbc360d SA-361 Commit 1: headersHelper 欄位、來源標記與執行器

本次修正與原因:
- CI NEWFAIL run 53157636326（head 8353cd199e，SA-361-verify-fail.md 第 3 段）：`d280_command_guard::no_direct_command_new_outside_exceptions`。Commit 1 新增 `crates/oh-my-moda-mcp/src/headers_helper.rs`，以 `tokio::process::Command::new("sh")` 啟動外部程式，觸犯 D-280：產品程式碼啟動外部程式須走 `sensitive_command` / `sensitive_tokio_command`，例外僅逐檔列出。
- 本次修正：`headers_helper.rs` 改由 `oh_my_moda_config::env::subprocess::sensitive_tokio_command("sh")` 建立子行程，保持「先移除繼承憑證、再設定 extra_env」順序；不增 command_guard 例外檔。本機 `cargo check -p oh-my-moda-mcp --tests` QUICK PASS；GitHub quick-test `oh-my-moda-config d280_command_guard::no_direct_command_new_outside_exceptions` QUICK PASS（run 53164633624，1 通過）。
- handoff/ 無變更（Commit 2 已以 merge-base 還原 SA-361-lead.md，merge-guard 條件已解除；branch 僅含 crates/ 與 docs/notes/ 變更）。
- 先前 Commit 1 的 health/tests.rs 編譯修正（run 53149437567）隨本次重推一同重驗。

驗收條件 (Commit 1 範圍):
- McpServerEntry 接受 headers_helper 字串欄位（非字串/空字串由 serde 忽略，警告留待 Commit 2）
- McpServer.source() 正確回傳各來源：User/Local/Project/Flag/Agent/Plugin
- headersHelper 執行器：sh -c 執行、stdin 關閉、10 秒逾時 killpg 整個行程群組、stdout 上限 64 KB、stderr 捨捨
- merge_headers：同名標頭以 helper 為準（不分大小寫）；Host/Content-Length/Transfer-Encoding/Connection/Accept/Content-Type/mcp-session-id/mcp-protocol-version/mcp-method/mcp-name/mcp-param-* 不被覆寫
- 單元測試 12 通過；module_lint MODULE-LINT OK；cargo check 三 crate 通過；cargo test config 1351 通過
- command_guard D-280 測試通過（本次修正）
