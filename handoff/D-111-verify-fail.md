**Task ID:** D-111
**來源：** 任務分支 `D-111-swe-20262544` 的 PR #920 CI FAIL（run 52226671014）（head a9aede71dd050ff9410e16b412ad001d8c577687），PR https://github.com/wusung/oh-my-moda/pull/920
**失敗項目**：CI FAIL（run 52226671014）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 52226671014 job=lint

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-111` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #920 merge-guard FAIL（head a3ae56a7f255ea588cec265ba0e0f7d0e33efb77）
**來源：** 任務分支 `D-111-swe-20262544` 的 PR #920 merge-guard FAIL（head a3ae56a7f255ea588cec265ba0e0f7d0e33efb77），PR https://github.com/wusung/oh-my-moda/pull/920
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> task PR 不得改 handoff/（交接單只在主 tree 維護，經 PR 帶入會讓本機 main 無法同步）：handoff/D-111-swe-20262544.md——請 git checkout <merge-base> -- handoff/ 還原後重推

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-111` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #934 CI FAIL（run 52315748308）（head df4480820a9ad4b4db634cb8c91082e1f5b496c1）
**來源：** 任務分支 `D-111-swe-20262555` 的 PR #934 CI FAIL（run 52315748308）（head df4480820a9ad4b4db634cb8c91082e1f5b496c1），PR https://github.com/wusung/oh-my-moda/pull/934
**失敗項目**：CI FAIL（run 52315748308）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 52315748308 job=lint

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-111` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
