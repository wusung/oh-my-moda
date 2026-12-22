**Task ID:** D-117
**來源：** 任務分支 `D-117-swe-20262209` 的 PR #603 review agent FAIL（head e61d69c88e92044c949f1ba998e486baba6ffa3a），PR https://github.com/wusung/oh-my-moda/pull/603
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> D-117｜實作缺陷｜守衛可用陣列寫法繞過，違反 FR-293-13／AC-293-12。專案檔 `ommd.json` 寫 `{"permissions":["bypassPermissions"]}`（或 `["default","auto"]`，第二個元素是 prompts）時，`project_mode_guard.rs` 的 `strip()` 在 `obj.get_mut("permissions")?.as_object_mut()?` 直接回傳 `None`，不移除也不警告。之後 `Settings::from_obj` 仍會解析成功:`PermissionsSettings`（settings.rs:338）用 derive 的 `Deserialize`，各欄位都有預設值或 skip，serde_derive 1.0.230 會產生 `visit_seq`，serde_json 1.0.157 的 `deserialize_struct` 接受 `Value::Array`，依欄位順序填入 mode、prompts，沒有 failure、不觸發 fail-close

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-117` 重推（PR 更新後重新 review）。只修本任務的問題。

**Lead 裁決（2026-12-22，已讀碼核對，以本節為準）：**
- 根因在 `Settings::from_obj`：`permissions` 是陣列時仍解析成功。後果不只是繞過守衛：合併時陣列會取代整個物件，使用者層的 `deny` 規則也一起消失。
- 修法放在 `from_obj`，不要在 `strip()` 裡逐一處理陣列內容：`permissions`、`sandbox` 的值存在但不是 JSON 物件時，一律算該區段解析失敗，走現有的 fail-closed 流程（加入 `failures`、`strip_failed` 移除、權限相關呼叫拒絕）。所有設定層同一規則。
- 失敗訊息須以 `permissions：`／`sandbox：` 開頭，現有的 fail-closed 判定才會生效。`strip()` 的行為維持不變。
- 測試（在既有的子模組測試檔）：
  1. 專案層 `{"permissions":["bypassPermissions"]}` 與 `{"permissions":["default","auto"]}`：模式與 prompts 都沒有放寬，有警告，fail-closed 成立。
  2. 使用者層有 `deny`，專案層 `permissions` 為陣列（含空陣列）：使用者的 `deny` 仍在。
  3. `permissions` 為字串、數字、`null`：不放寬，也不會移除使用者的 `deny`。
  4. `sandbox` 為陣列：fail-closed 成立，使用者層的 `sandbox` 設定仍在。
  5. 正常物件寫法的既有測試全部通過。
- 優先序：排在下一個空位的第一順位（D-113、D-121 等本 PR 合入）。
- 狀態：以上修正已在 ae3fbfa95 完成並重推，不要重做。

**分類：** 實作缺陷

---

## 衝突退回（lead，2026-12-22 23:12，head ae3fbfa955944a35212cf00b896fddf0d269b8df；**本次只做這一段**）

**退回原因：** 衝突

- GitHub 判定 PR #603 為 CONFLICTING，無法合併。原因：本分支與 main 有兩個共同祖先（6c891d4dd、1f4252996，因分支先前併入 D-100）。GitHub 以 6c891d4dd 比對時 `scripts/module-baseline.json` 衝突；本機 git 會合併兩個祖先，lead 以 `git merge-tree` 試算沒有衝突。
- 做法（不要 rebase、不要 force）：
  1. `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-117-swe-20262209 merge main`。預期自動完成。
  2. 即使沒有衝突，也要在 worktree 根目錄執行 `python3 -I scripts/py/module_lint.py`，並以 `git diff main -- scripts/module-baseline.json` 確認沒有任何數值高於 main。數值與實測不符時，用 `python3 -I scripts/py/module_lint.py --write-baseline` 重寫後 commit。
  3. 確認 `git merge-base --all main HEAD` 只剩一個結果。
  4. 本機測試：`cargo check --workspace --tests`、`cargo test -p oh-my-moda-config --no-fail-fast`，以及 oh-my-moda-cli 中與 D-117 相關的測試檔。全套由 CI 判定。
  5. 以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-117` 重推，再以 `gh pr view 603 --json mergeable` 確認不是 CONFLICTING，結果貼在交接單 Reply。
- 不要新增其他修改。若合併後測試失敗，只修合併造成的問題，並在 Reply 說明。

**分類：** 實作缺陷

## 重驗：PR #603 與 main 衝突（head ae3fbfa955944a35212cf00b896fddf0d269b8df）
**來源：** 推進器（pr_pump.py scan）：分支 `D-117-swe-20262209` 的 PR #603 與 main 衝突（head ae3fbfa955944a35212cf00b896fddf0d269b8df），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/D-117-swe-20262209 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-117-swe-20262209 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-117-swe-20262209 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-117` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷
