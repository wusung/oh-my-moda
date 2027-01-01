**Task ID:** SA-361
**PR:** #1216 https://github.com/wusung/oh-my-moda/pull/1216
**分支：** SA-361-swe-20262985
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-361-swe-20262985
**Head：** 8353cd199eadf0f3b95e3d11c2322b5402d371ed
**標題：** headersHelper 欄位、來源標記與執行器：修 CI（health 測試未隨新欄位與參數更新），重推 PR #1216
**開立：** task_pr.py 2027-01-01 23:18:22（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-361
分支: SA-361-swe-20262985
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-361-swe-20262985
派工單: /home/ubuntu/Workspace/oh-my-moda-wt/SA-361-swe-20262985/handoff/SA-361-lead.md
規格: /home/ubuntu/Workspace/oh-my-moda/handoff/SPEC-next2-20261231-triage.md 第 5 項
條文: /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-396-mcp-headers-helper.md

git log --oneline main..HEAD:
8353cd199e SA-361: 修 CI：health 測試未隨 McpServer::new source 參數與 headers_helper 欄位更新
09cffb88df SA-361: 還原 handoff/，task PR 不得改動交接單；補寫 swe-20262994 筆記
9d95993781 SA-361: Commit 1 回覆寫入 handoff
1c2fbc360d SA-361 Commit 1: headersHelper 欄位、來源標記與執行器

本次修正與原因:
- CI FAIL：oh-my-moda-cli `cargo test` 建置失敗（SA-361-verify-fail.md，run 53149437567；cargo test 編譯失敗，log 無測試結果）。Commit 1 給 `McpServer::new` 新增 `source` 參數、給 `McpServerEntry`/`McpServerConfig` 新增 `headers_helper` 欄位，卻未更新 `commands/mcp/health/tests.rs`：兩個結構體直接量缺 `headers_helper` 欄位，兩次 `super::check(...)` 呼叫缺第 4 個 `McpSource` 參數。
- 本次修正：補 `headers_helper: None`、補 `McpSource::Flag` 參數、匯入 `McpSource`。`cargo test --tests` 編譯通過；headers_helper 12 測試、config 1351 測試、cli mcp 61 測試皆通過；module_lint MODULE-LINT OK。
- handoff/ 無變更（Commit 2 已以 merge-base 還原 SA-361-lead.md，merge-guard 條件已解除；branch 僅含 crates/ 與 docs/notes/ 變更）。

驗收條件 (Commit 1 範圍):
- McpServerEntry 接受 headers_helper 字串欄位（非字串/空字串由 serde 忽略，警告留待 Commit 2）
- McpServer.source() 正確回傳各來源：User/Local/Project/Flag/Agent/Plugin
- headersHelper 執行器：sh -c 執行、stdin 關閉、10 秒逾時 killpg 整個行程群組、stdout 上限 64 KB、stderr 捨棄
- merge_headers：同名標頭以 helper 為準（不分大小寫）；Host/Content-Length/Transfer-Encoding/Connection/Accept/Content-Type/mcp-session-id/mcp-protocol-version/mcp-method/mcp-name/mcp-param-* 不被覆寫
- 單元測試 12 通過；module_lint MODULE-LINT OK；cargo check 三 crate 通過；cargo test config 1351 通過
