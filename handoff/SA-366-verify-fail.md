**Task ID:** SA-366
**來源：** 推進器（pr_pump.py scan）：分支 `SA-366-swe-20262757` 的 PR #1087 與 main 衝突（head 4ff149399cd4f3bbadf146ee3a9e5065b881ce14），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-366-swe-20262757 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-366-swe-20262757 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑）），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-366-swe-20262757 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-366` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #1097 CI FAIL（run 52952467999）（head bc373ee530d48deb97e10a1667ec93bc0937e6ff）
**來源：** 任務分支 `SA-366-swe-20262771` 的 PR #1097 CI FAIL（run 52952467999）（head bc373ee530d48deb97e10a1667ec93bc0937e6ff），PR https://github.com/wusung/oh-my-moda/pull/1097
**失敗項目**：CI FAIL（run 52952467999）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 1 ommd::commands::auth::chatgpt::tests::labels_fall_back_to_the_subject_and_drop_control_codes run=52952467999 base=52936080510

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-366` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

### Lead 指示（2026-12-31，優先於上面的建議修正點）

原因已查明：`commands/auth/chatgpt.rs` 的 `label` 用 `for_stdout`，只有 stdout 是終端時才去除控制碼；CI 沒有終端，所以測試失敗。測試的期望正確，不可修改。

修正、commit、併入 main、測試與更新 PR #1097 都寫在同一支腳本，只做這一步：

1. 用 Bash 工具（`run_in_background: true`）執行 `bash /tmp/lead-3662/ci.sh > /tmp/lead-fix2/3662e.out 2>&1`，再 `ls -l /tmp/lead-fix2/3662e.out`，回覆「已啟動」並停下。
2. 執行期間不改檔、不 commit、不自己跑測試，也不要自己執行 `task_pr.py`（腳本會更新 PR，說明也由腳本填寫）。

## 重驗：PR #1097 review agent FAIL（head 8678ee51577314ef54735a16b4c28aca03a432e3）
**來源：** 任務分支 `SA-366-swe-20262771` 的 PR #1097 review agent FAIL（head 8678ee51577314ef54735a16b4c28aca03a432e3），PR https://github.com/wusung/oh-my-moda/pull/1097
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-366｜實作缺陷｜FR-324-12「登入成功後顯示一次」在 NoPlan 後重新登入的路徑完全不顯示。重現:帳號檔為空 → `ommd auth login --provider chatgpt`（或 `/login chatgpt`）且未同意訂閱額度 → `oh-my-moda/crates/oh-my-moda-agent/src/auth/chatgpt/sign_in.rs:60` 以 `remember` 寫入一筆沒有 token 的身分 → 依錯誤訊息重新登入並同意 → 登入成功，但 `oh-my-moda/crates/oh-my-moda-cli/src/commands/auth/chatgpt.rs:69` 的 `saved.accounts().is_empty()` 為 false，「對話內容會送到 OpenAI、用量管理網址」的說明一次都沒出現，之後登入也不會再出現。實作符合 `handoff/SA-366-swe-20262765.md` 裁決 11 的字面條件，但該條件沒有涵蓋 NoPlan。修法:改以「是否曾成功登入並顯示過說明」判斷（例如在帳號

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-366` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

### Lead 指示（2027-01-01，優先於上面的建議修正點）

**執行者：swe-20262775**

review 的意見成立。在 worktree `/home/ubuntu/Workspace/oh-my-moda-wt/SA-366-swe-20262771` 修正，一個 commit：

1. `agent/src/auth/chatgpt/accounts.rs` 的 `SavedFile`、`Saved` 加布林欄位 `notice_shown`（`#[serde(default)]`）。
2. `cli/src/commands/auth/chatgpt.rs` 的 `login`：登入成功後，`notice_shown` 為否時印出說明，並在 `store.update` 內設為真。不再看 `saved.accounts().is_empty()`。
3. 登出（單一帳號與全部）保留這個欄位；帳號檔若會被刪除，改成留下空清單與欄位。登出後檔案不得殘留 token，既有斷言不變。
4. 測試：先只有 `remember` 寫入、沒有 token 的身分，成功登入後說明出現一次；同一帳號登出再登入，不再出現；`auth login` 與 `/login` 各測一次。
5. check、lint 通過後停下，通知 lead 審查。不要自行執行 `task_pr.py`。

### swe-20262775 Reply（SA-366 說明旗標，2027-01-01）

- commit `ff6baf16e`（`/home/ubuntu/Workspace/oh-my-moda-wt/SA-366-swe-20262771`）。`check -p agent -p cli --tests` exit=0、`MODULE-LINT OK 1686`。Actions 測試未跑，未執行 `task_pr.py`。
- `accounts.json` 加 `notice_shown`（`serde(default)`；為否時不寫出，既有檔案內容不變）；`Store::take_notice()` 在 `update` 內檢查並設定；`login` 不再看帳號清單是否為空。登出兩種路徑本來就只清 token、不刪檔，旗標保留。
- **與指示第 4 點不同**：沒有 `auth login`、`/login` 各一個成功登入測試。執行檔端點固定是 OpenAI，CLI 測試不能走到換取 token。改測儲存層（`accounts/tests.rs`：只記住身分 → 登入取得一次 → 登出後檔案無 token → 再登入不再取得）；兩個入口都呼叫同一個 `chatgpt::login`。若需要端到端測試，要另加端點注入點，請裁決。
- 升級影響：已登入、檔案沒有旗標的使用者，下次登入會再看到一次說明。

### Lead 審查 `ff6baf16e`（2027-01-01）：通過，補一處後放行

- 接受儲存層的替代測試，不加端點注入點：正式執行檔不應有可改登入端點的開關。
- 補一處：`login` 中 `store.take_notice()?` 在登入已成功、讀寫旗標失敗時會讓整個登入回報失敗。改為 `store.take_notice().unwrap_or(true)`：無法確認時就顯示說明。
- 然後背景執行 `bash /tmp/lead-fix2/gh-ready.sh bash /tmp/lead-pr3/sa366h/run.sh > /tmp/lead-fix2/366h.out 2>&1`，更新 PR #1097。

## 重驗：PR #1097 與 main 衝突（head 7234549928be36e81c2f05341c59caa5ce11d853）
**來源：** 推進器（pr_pump.py scan）：分支 `SA-366-swe-20262771` 的 PR #1097 與 main 衝突（head 7234549928be36e81c2f05341c59caa5ce11d853），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-366-swe-20262771 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-366-swe-20262771 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑）），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-366-swe-20262771 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-366` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #1097 與 main 衝突（head 2d3c686c8baedd8dde0efc1fa87d55eb89c9518b）
**來源：** 推進器（pr_pump.py scan）：分支 `SA-366-swe-20262771` 的 PR #1097 與 main 衝突（head 2d3c686c8baedd8dde0efc1fa87d55eb89c9518b），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-366-swe-20262771 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-366-swe-20262771 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑）），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-366-swe-20262771 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-366` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #1097 與 main 衝突（head 8e8929e9285719d78ba8c93f0d7b12ad8b01229b）
**來源：** 推進器（pr_pump.py scan）：分支 `SA-366-swe-20262771` 的 PR #1097 與 main 衝突（head 8e8929e9285719d78ba8c93f0d7b12ad8b01229b），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-366-swe-20262771 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-366-swe-20262771 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑）），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-366-swe-20262771 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-366` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷
