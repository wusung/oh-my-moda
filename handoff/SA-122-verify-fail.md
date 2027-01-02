**Task ID:** SA-122

**lead 指示（2027-01-02，head aad2e850f0 的修正，最優先讀）：** (1) PR 不得帶 `handoff/`：在 worktree 執行 `git restore --source="$(git merge-base main HEAD)" --staged --worktree -- handoff/SA-122-swe-20263013.md` 後 commit（該檔的回報改寫到主 tree 的交接單）。(2) 修 CI 失敗 `d135_protected_paths::deeply_nested_scripts_do_not_overflow_the_stack`。(3) 併 main 後重推，不做其他改動。

**來源：** 任務分支 `SA-122-swe-20263013` 的 PR #1221 CI FAIL（run 53175222347）（head e611664db4147d3b73a0b9f9c503b2925a137034），PR https://github.com/wusung/oh-my-moda/pull/1221
**失敗項目**：CI FAIL（run 53175222347）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 1 d201_hook_events::hooks_command_lists_supported_events run=53175222347 base=53096499553

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-122` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #1221 CI FAIL（run 53184211558）（head fe560d78a8386b434b5c90f2c734550244d39543）
**來源：** 任務分支 `SA-122-swe-20263013` 的 PR #1221 CI FAIL（run 53184211558）（head fe560d78a8386b434b5c90f2c734550244d39543），PR https://github.com/wusung/oh-my-moda/pull/1221
**失敗項目**：CI FAIL（run 53184211558）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 53184211558 job=lint

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-122` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #1221 CI FAIL（run 53190523572）（head 8a9e797cda40432e015246ddd457f49b78bec364）
**來源：** 任務分支 `SA-122-swe-20263013` 的 PR #1221 CI FAIL（run 53190523572）（head 8a9e797cda40432e015246ddd457f49b78bec364），PR https://github.com/wusung/oh-my-moda/pull/1221
**失敗項目**：CI FAIL（run 53190523572）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 1 d135_protected_paths::deeply_nested_scripts_do_not_overflow_the_stack run=53190523572 base=53096499553

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-122` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #1221 CI FAIL（run 53204080491）（head 5fb23189331f8fc680d7130c6acb31a3e71f2658）
**來源：** 任務分支 `SA-122-swe-20263013` 的 PR #1221 CI FAIL（run 53204080491）（head 5fb23189331f8fc680d7130c6acb31a3e71f2658），PR https://github.com/wusung/oh-my-moda/pull/1221
**失敗項目**：CI FAIL（run 53204080491）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 2 d135_protected_paths::deeply_nested_scripts_do_not_overflow_the_stack,sa376_mtls::endpoint_refuses_without_a_client_certificate run=53204080491 base=53188913091

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-122` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #1221 CI FAIL（run 53269641618）（head c497026d018faa443652ec9019f12f6745453d34）
**來源：** 任務分支 `SA-122-swe-20263013` 的 PR #1221 CI FAIL（run 53269641618）（head c497026d018faa443652ec9019f12f6745453d34），PR https://github.com/wusung/oh-my-moda/pull/1221
**失敗項目**：CI FAIL（run 53269641618）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 1 d135_protected_paths::deeply_nested_scripts_do_not_overflow_the_stack run=53269641618 base=53265915155

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-122` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #1221 CI FAIL（run 53275286165）（head 0fcf2e0fcf8a37b8074e97becd26f186cc06ece2）
**來源：** 任務分支 `SA-122-swe-20263013` 的 PR #1221 CI FAIL（run 53275286165）（head 0fcf2e0fcf8a37b8074e97becd26f186cc06ece2），PR https://github.com/wusung/oh-my-moda/pull/1221
**失敗項目**：CI FAIL（run 53275286165）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 1 d135_protected_paths::deeply_nested_scripts_do_not_overflow_the_stack run=53275286165 base=53265915155

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-122` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
