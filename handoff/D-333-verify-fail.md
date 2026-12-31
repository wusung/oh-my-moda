**Task ID:** D-333
**來源：** 任務分支 `D-333-swe-20262701` 的 PR #1045 CI FAIL（run 52741035489）（head 1664a5c7786ef987d54874c9c46c5fbf0bc12a5e），PR https://github.com/wusung/oh-my-moda/pull/1045
**失敗項目**：CI FAIL（run 52741035489）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 4 ommd::commands::mcp::health::tests::error_with_data_keeps_code_and_message,ommd::commands::mcp::health::tests::json_rpc_error_message_is_captured,ommd::commands::mcp::health::tests::normal_initialize_is_ok,ommd::commands::mcp::health::tests::sse_data_prefix_error_is_detected run=5274103

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-333` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

### lead 補充：只修測試的假伺服器，照下列步驟做（2026-12-30，優先於上面的「建議修正點」）

4 項失敗都在 `oh-my-moda-cli` 的 `commands/mcp/health/tests.rs`，產品碼沒有問題：假伺服器的回應把 `id` 寫死為 1，D-333 之後第一個請求是 `server/discover`，`initialize` 的 id 是 2，對不上就被當成沒有回答。修正檔讓假伺服器回覆請求的 `id`，斷言不改。已通過 `check` 與 module_lint。

這些是執行檔的單元測試，`quick_test.py test` 跑不到，不用跑，由 PR 的 CI 驗證。不寫筆記，不改其他檔案。

1. Bash `bash /tmp/lead-333/repush9.sh`（timeout 600000），貼完整輸出。它會套用修正、commit、跑 `check`、重推 PR #1045。印出「停止」或失敗時停下回報，不要自行解決。
2. 最後一行是 `TASKPR OPEN` 就完成。不合併、不移除 worktree。

### lead 補充：D-330 合入後又與 main 衝突，再重推一次（2026-12-30）

上一節已完成（head `f228a1f23`），不要重做。衝突只有 `tests/it/main.rs` 的相鄰登記行。程式碼、測試、文件都不要改，不寫筆記。

1. Bash `bash /tmp/lead-333/repush10.sh`（timeout 600000），貼完整輸出。印出「停止」或失敗時停下回報，不要自行解決。
2. 最後一行是 `TASKPR OPEN` 就完成。不合併、不移除 worktree。
