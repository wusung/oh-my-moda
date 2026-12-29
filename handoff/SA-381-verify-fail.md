**Task ID:** SA-381
**來源：** 任務分支 `SA-381-swe-20262588` 的 PR #957 CI FAIL（run 52434582654）（head a0027d86d8bb2b738afa6e10c32d7b811357c270），PR https://github.com/wusung/oh-my-moda/pull/957
**失敗項目**：CI FAIL（run 52434582654）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 1 d084_subagent_tools::only_unknown_names_leaves_no_tools_and_warns run=52434582654 base=52425344396

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-381` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

### lead 補充：失敗原因與修法（2026-12-29）

完整 CI 5939 項只有 1 項失敗：`d084_subagent_tools::only_unknown_names_leaves_no_tools_and_warns`（預期 4 次請求，實際 3 次）。**產品行為正確，要改的是這個舊測試。** 它驗證「`tools` 全是未知名稱時，以零個工具啟動子代理」；AC-332-07（B3，對標 Claude Code）改為直接拒絕，不送子代理請求。

1. 只改這一項，不改產品碼，也不動共用的 `delegate()`（其他測試仍需要 4 次請求）：
   - 改名為 `only_unknown_names_refuses_to_spawn`，直接呼叫 `ommd(...)`，腳本為「Agent 工具呼叫 → 結束文字」。
   - 斷言：請求共 2 次，都是主會話；第 2 次請求的 `tool_result` 含 `would be spawned with zero tools`，`is_error` 為 true；標記檔不存在。
   - 註解寫明依 AC-332-07 取代舊行為。對照組是同檔其他「有部分有效名稱」的測試，保留不動。
   - 原測試還檢查 stderr 出現一次未知工具名稱的警告。先查現在是否仍會印：會印就保留斷言；不會印就在 Reply 說明，錯誤訊息已足夠，不必補回。
2. **先併 main 再推。** D-313（PR #955）也改 `tool/agent.rs`，若它已合入會有衝突：兩邊都保留，D-313 的 `mod parent_mode` 與 `new_subagent()`，SA-381 的 `mod listing`、`deny_rules()`、`visible_types()` 與零工具檢查。有手動解衝突時，合併 commit 先給 lead 審；沒有衝突就直接推。
3. GitHub 測試：cli `d084_`、`sa381_`；D-313 已合入時加 `d313_`。附 run 編號與通過數。
4. 筆記加一點：改變既有行為時，用 `rg` 找出驗證舊行為的測試一起改。
5. 完成後 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-381`。

### lead 補充：D-313 已合入 main（2026-12-29）

PR #955 已合入（main `cf3ded27a`）。修正時先 `git merge main`，`tool/agent.rs` 的衝突兩邊都要保留：D-313 的 `mod parent_mode`、`new_subagent()`（走 `new_agent`），以及 SA-381 的 `mod listing`、`deny_rules()`、`visible_types()` 與零工具檢查。合併 commit 先給 lead 審，再在合併後的 HEAD 跑 cli `sa381_`、`d313_`、`d084_`，全過才以 `task_pr.py open SA-381` 更新 PR #957。

### lead 審查：153400c71（併 main，2026-12-29）

**通過。** `tool/agent.rs` 的 `listing`、`parent_mode` 都保留，其他檔與自動合併結果相同；`d084` 改寫的測試符合 AC-332-07（只有 2 次請求、`is_error`、完整訊息、沒有執行工具）。module_lint OK 1239。`d084_` 11 passed（run 52437814892）。

cli `sa381_`、`d313_` 也通過後，直接以 `task_pr.py open SA-381` 更新 PR #957，不必再等 lead。
