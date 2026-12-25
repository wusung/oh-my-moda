**Task ID:** SA-119
**來源：** 任務分支 `SA-119-swe-20262188` 的 PR #593 review agent FAIL（head 173a88f1667042c2daaefd1f46e6759953a838b4），PR https://github.com/wusung/oh-my-moda/pull/593
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-119｜實作缺陷｜`tests/code_review_review_md_test.rs` 中 `RuleMock` 新增欄位 `fix_patch` 從未被讀取，`cargo check --workspace --tests` 會產生新的 dead_code 警告，違反「無新增 warning」驗收條件；請移除該欄位或加上 `#[allow(dead_code)]` 後重推。

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-119` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #595 review agent FAIL（head 852ad9e36ab2939bf246364cc29d8bd18b8168b0）
**來源：** 任務分支 `SA-119-swe-20261653` 的 PR #595 review agent FAIL（head 852ad9e36ab2939bf246364cc29d8bd18b8168b0），PR https://github.com/wusung/oh-my-moda/pull/595
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-119｜實作缺陷｜diff 包含 14 檔與 SA-119 無關的其他任務變更（SA-138 QA/測試報告、hook.rs／hook/tests.rs／interrupt.rs 心跳代碼、PR-594 done/review、RELEASE-fail 分級、SA-111 backport、SA-180 backport、SA-210、SA-312），違反「只修本任務的問題；未動其他任務相關檔」驗收條件；diff 中無任何 code_review.rs 變更，SA-119 應為 `/code-review` 載入並套用 REVIEW.md 規則（FR-110-01～08，REQ-110／REQ-276／REQ-060），所有代碼變更皆為 SA-138，與本任務無關；merge-platform 手冊 Head 欄 `9a9cc6713` 與 PR head `852ad9e36ab2939bf246364cc29d8bd18b8168b0` 不符。

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-119` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #595 merge-guard FAIL（head 228c52c533f709e2232665d43f7ae5db79a1e1b5）
**來源：** 任務分支 `SA-119-swe-20261653` 的 PR #595 merge-guard FAIL（head 228c52c533f709e2232665d43f7ae5db79a1e1b5），PR https://github.com/wusung/oh-my-moda/pull/595
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> task PR 不得改 handoff/（交接單只在主 tree 維護，經 PR 帶入會讓本機 main 無法同步）：handoff/RELEASE-fail-v0.8.0-rc.16-triage.md handoff/SA-119-merge-platform.md——請 git checkout <merge-base> -- handoff/ 還原後重推

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-119` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #814 merge-guard FAIL（head ebd06848f67a557efdfb862fa1ce448f39840070）
**來源：** 任務分支 `SA-119-swe-20262421` 的 PR #814 merge-guard FAIL（head ebd06848f67a557efdfb862fa1ce448f39840070），PR https://github.com/wusung/oh-my-moda/pull/814
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> crates/ 沒有任何改動（程式碼任務沒有程式碼）；純文件任務請在 PR 說明寫「**純文件：** 是」，純設定任務寫「**純設定：** 是」

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-119` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
