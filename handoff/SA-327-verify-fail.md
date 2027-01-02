**Task ID:** SA-327
**來源：** 推進器（pr_pump.py scan）：分支 `SA-327-swe-20262907` 的 PR #1211 與 main 衝突（head ccad479e5896ea7829cd1b85ac51c8d1a3935318），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-327-swe-20262907 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-327-swe-20262907 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑）），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-327-swe-20262907 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-327` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #1211 CI FAIL（run 53127505829）（head b26bd7f2485fa22b69f55c0b2db3ac92e1f54a57）
**來源：** 任務分支 `SA-327-swe-20262907` 的 PR #1211 CI FAIL（run 53127505829）（head b26bd7f2485fa22b69f55c0b2db3ac92e1f54a57），PR https://github.com/wusung/oh-my-moda/pull/1211
**失敗項目**：CI FAIL（run 53127505829）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 1 d148_rules::d392_glob_deny_checks_path_param run=53127505829 base=53096499553

**建議修正點**（CI FAIL + review agent FAIL，合併一起修正）：

1. CI NEWFAIL `d148_rules::d392_glob_deny_checks_path_param`（run 53127505829，base 53096499553）：glob deny 規則未檢查 `path` 參數，只看 `pattern`，導致可繞過；需同時檢查 `path` 指向的目錄（deny 或 blockReads 命中 `path` → 拒絕）。
2. `read_fence.rs` 刪除了 `use std::future::Future;`，但 `pub async fn scope<F: Future>(...)` 仍以 `Future` 做泛型上界，名稱未繫結 → `oh-my-moda-agent` 無法編譯，CI build/test 無法通過。需補回 `use std::future::Future;`（主分支第 13 行；插入 thread_local 後約第 20 行）。
3. glob.rs 刪除了 `path` 參數、mtime 排序與 100 筆上限，且 `sort`/`limit` 靜默忽略而不回 `InputValidationError`（`file_use` 與 `invoke_filtered`；第 468-469 區註記稱會回 `InputValidationError`，實作卻不回），違反 REQ-250 FR-250-05-01／FR-250-05-02、AC-250-05-01／AC-250-05-02／AC-250-05-03；合併訊息宣稱「併入 main 的 sort/limit 參數驗證」並未併入。需恢復 `path` 參數與 sort/limit 驗證。
4. 同時移除 `mod tests;`，glob/tests.rs 中四項測試（invoke_filtered_rejects_sort_and_limit、invoke_filtered_path_limits_search_root、invoke_filtered_sorts_by_mtime_oldest_first、invoke_filtered_limit_100_with_hint）淪為孤立檔，對應行為不再受測。需恢復 `mod tests;`，讓四項測試生效。
5. 備註：live_turn.rs 新增 `tool_finished(id, text, is_error)` 與 `finished` HashMap，但程式碼中沒有任何 `tool_finished(` 呼叫點，且 `run_group` 不存在 → 生產碼中 `finished` 永遠為空，建議後續補上接線或移除死碼（非可重複執行時缺陷，列為後續）。
6. 備註：glob.rs `use std::path::Path;` 疑似未使用，且檔案無結尾換行；CI 若執行 `cargo fmt --check` 或以 `-D warnings` 編譯會被 flag，由合併腳本另行判定，不列為 FAIL。

在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-327` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #1211 CI FAIL（run 53139735410）（head 024262f2d52b26c0d011c061003d1fa379240083）
**來源：** 任務分支 `SA-327-swe-20262907` 的 PR #1211 CI FAIL（run 53139735410）（head 024262f2d52b26c0d011c061003d1fa379240083），PR https://github.com/wusung/oh-my-moda/pull/1211
**失敗項目**：CI FAIL（run 53139735410）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 1 sa321_symlink_rules::c5_search_results_skip_links_to_denied_files run=53139735410 base=53096499553

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-327` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #1211 與 main 衝突（head 83eb7c704a0e4c861e035df63a4a9e1736151d3e）
**來源：** 推進器（pr_pump.py scan）：分支 `SA-327-swe-20262907` 的 PR #1211 與 main 衝突（head 83eb7c704a0e4c861e035df63a4a9e1736151d3e），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-327-swe-20262907 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-327-swe-20262907 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑）），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-327-swe-20262907 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-327` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷
