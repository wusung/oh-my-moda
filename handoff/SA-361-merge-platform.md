**Task ID:** SA-361
**PR:** #1216 https://github.com/wusung/oh-my-moda/pull/1216
**分支：** SA-361-swe-20262985
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-361-swe-20262985
**Head：** 6f268f3fd313a50ac202d63c67645e59398fe5f7
**標題：** headersHelper 欄位、來源標記與執行器：修 CI（health 測試未隨新欄位與參數更新），重推 PR #1216
**開立：** task_pr.py 2027-01-02 01:03:41（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-361
分支: SA-361-swe-20262985
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-361-swe-20262985
派工單: /home/ubuntu/Workspace/oh-my-moda-wt/SA-361-swe-20262985/handoff/SA-361-lead.md
規格: /home/ubuntu/Workspace/oh-my-moda/handoff/SPEC-next2-20261231-triage.md 第 5 項
條文: /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-396-mcp-headers-helper.md

git log --oneline main..HEAD:
6f268f3fd3 SA-361: headers_helper 行程啟動登入 callsite_lint 清單，修 lint CI 失敗
0534559073 SA-361: headersHelper 執行器改走 sensitive_tokio_command，修 D-280 command_guard CI 失敗
8353cd199e SA-361: 修 CI：health 測試未隨 McpServer::new source 參數與 headers_helper 欄位更新
09cffb88df SA-361: 還原 handoff/，task PR 不得改動交接單；補寫 swe-20262994 筆記
9d95993781 SA-361: Commit 1 回覆寫入 handoff
1c2fbc360d SA-361 Commit 1: headersHelper 欄位、來源標記與執行器

本次修正與原因:
- CI NEWFAIL run 53157636326（head 8353cd199e，SA-361-verify-fail.md 第 3 段）：`d280_command_guard::no_direct_command_new_outside_exceptions`。Commit 1 新增 `crates/oh-my-moda-mcp/src/headers_helper.rs`，以 `tokio::process::Command::new("sh")` 啟動外部程式，觸犯 D-280；已改由 `oh_my_moda_config::env::subprocess::sensitive_tokio_command("sh")` 建立子行程，保持「先移除繼承憑證、再設定 extra_env」順序，不增 command_guard 例外檔。
- CI lint FAIL run 53164877264（head 0534559073，SA-361-verify-fail.md 第 4 段）：job=lint。`callsite_lint.py` FAIL：`mcp/headers_helper.rs:57` 呼叫 `sensitive_tokio_command("sh")` 1 次，超過 `scripts/callsites.json` `spawn` 規則允許的 0 次。本次將 `mcp/headers_helper.rs`（1 次，行程啟動入口）登入 `scripts/callsites.json` `spawn` allow 清單並附理由，本機 callsite_lint 與 module_lint 均 OK。
- merge-guard FAIL（head 9d95993781，SA-361-verify-fail.md）：task PR 不得改 handoff/，已以 merge-base 還原 `handoff/SA-361-lead.md`，條件已解除；branch 僅含 crates/ 與 docs/notes/ 變更。
- 先前 Commit 1 的 health/tests.rs 編譯修正（run 53149437567）隨本次重推一同重驗。

本機驗證: callsite_lint OK、module_lint MODULE-LINT OK；GitHub quick-test `oh-my-moda-mcp --lib` QUICK PASS（run 53169830184，86 通過、0 失敗）。

驗收條件 (Commit 1 範圍):
- McpServerEntry 接受 headers_helper 字串欄位（非字串/空字串由 serde 忽略，警告留待 Commit 2）
- McpServer.source() 正確回傳各來源：User/Local/Project/Flag/Agent/Plugin
- headersHelper 執行器：sh -c 執行、stdin 關閉、10 秒逾時 killpg 整個行程群組、stdout 上限 64 KB、stderr 捨捨
- merge_headers：同名標頭以 helper 為準（不分大小寫）；Host/Content-Length/Transfer-Encoding/Connection/Accept/Content-Type/mcp-session-id/mcp-protocol-version/mcp-method/mcp-name/mcp-param-* 不被覆寫
- 單元測試 12 通過；module_lint MODULE-LINT OK；cargo check 三 crate 通過；cargo test config 1351 通過
- command_guard D-280 測試通過（本次修正）

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1216 a0fd2dc7249981d0ec94a75fd2fd6434ad7d9c2d（pr_merge.py）
