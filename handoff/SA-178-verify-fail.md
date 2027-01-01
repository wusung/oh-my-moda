**Task ID:** SA-178
**來源：** 任務分支 `SA-178-swe-20262781` 的 PR #1102 CI FAIL（run 52963415708）（head b4f3b088be6deb2ce84700b9766c800ba9016f9c），PR https://github.com/wusung/oh-my-moda/pull/1102
**失敗項目**：CI FAIL（run 52963415708）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 1 sa376_mtls::endpoint_refuses_without_a_client_certificate run=52963415708 base=52945311910

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-178` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #1219 merge-guard FAIL（head edd2e5e61c132843e5c609b24ba24fedd80541fa）
**來源：** 任務分支 `SA-178-swe-20262993` 的 PR #1219 merge-guard FAIL（head edd2e5e61c132843e5c609b24ba24fedd80541fa），PR https://github.com/wusung/oh-my-moda/pull/1219
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> task PR 不得改 handoff/（交接單只在主 tree 維護，經 PR 帶入會讓本機 main 無法同步）：handoff/SA-178-seg2a-lead.md——請 git checkout <merge-base> -- handoff/ 還原後重推

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-178` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #1219 merge-guard FAIL（head 7f97257d8cbc6389d3d66ed1411d9c902359c33a）
**來源：** 任務分支 `SA-178-swe-20262993` 的 PR #1219 merge-guard FAIL（head 7f97257d8cbc6389d3d66ed1411d9c902359c33a），PR https://github.com/wusung/oh-my-moda/pull/1219
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> task PR 不得改 handoff/（交接單只在主 tree 維護，經 PR 帶入會讓本機 main 無法同步）：handoff/D-346-merge-platform.md handoff/D-346-round-limit-lead.md handoff/D-346-swe-20263001.md handoff/D-346-verify-fail.md handoff/D-375-merge-platform.md——請 git checkout <merge-base> -- handoff/ 還原後重推

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-178` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #1219 review agent FAIL（head c485877e1a0515d448f3c276f8127a0c0b8c12c7）
**來源：** 任務分支 `SA-178-swe-20262993` 的 PR #1219 review agent FAIL（head c485877e1a0515d448f3c276f8127a0c0b8c12c7），PR https://github.com/wusung/oh-my-moda/pull/1219
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-178｜實作缺陷｜`create_dir_700`（oh-my-moda/crates/oh-my-moda-agent/src/tool/memory_dir.rs:500-503）會無條件把**既有**目錄權限改為 0700:`std::fs::set_permissions(dir, 0o700)` 在 `builder.create(dir)?` 之後不加「是否新建」判斷直接執行，違反 seg2a AC-1「新建目錄 0o700、既有目錄權限不變」以及 PR 決定「不用 ensure_dir_700」。狀態:既存 0755 記憶目錄；輸入:對該目錄執行 `memory write`（CLI 走 cli/memory.rs `write_memory`，agent 走 tool/memory.rs `write_memory`，兩者皆呼叫 `create_dir_700`）→ 結果:目錄權限被改為 0700。自測試 `new_dir_is_0700_existing_unchanged`（oh-my-moda/crates/oh-my-moda-cli/tests/it/s

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-178` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #1219 CI FAIL（run 53176763666）（head 5238b03736654f53aa2400b3d62b06634a667119）
**來源：** 任務分支 `SA-178-swe-20262993` 的 PR #1219 CI FAIL（run 53176763666）（head 5238b03736654f53aa2400b3d62b06634a667119），PR https://github.com/wusung/oh-my-moda/pull/1219
**失敗項目**：CI FAIL（run 53176763666）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 1 oh_my_moda_agent::tool::memory_dir::tests::project_key_for_non_ascii run=53176763666 base=53096499553

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-178` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #1219 CI FAIL（run 53183503005）（head 03d17e540473f2d2efed7f63a1639eca8ff1b061）
**來源：** 任務分支 `SA-178-swe-20262993` 的 PR #1219 CI FAIL（run 53183503005）（head 03d17e540473f2d2efed7f63a1639eca8ff1b061），PR https://github.com/wusung/oh-my-moda/pull/1219
**失敗項目**：CI FAIL（run 53183503005）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 1 sa376_mtls::endpoint_refuses_without_a_client_certificate run=53183503005 base=53096499553

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-178` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
