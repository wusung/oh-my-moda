**Task ID:** SA-180
**來源：** 任務分支 `SA-180-swe-20261441` 的 PR #186 merge-guard FAIL（head 3533a8cd433302ebb830dd081578e3a02dc3d752），PR https://github.com/wusung/oh-my-moda/pull/186
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> task PR 不得改 handoff/（交接單只在主 tree 維護，經 PR 帶入會讓本機 main 無法同步）：handoff/LEAD-dispatch-20261215-lead.md handoff/PR-163-done-platform.md handoff/RELEASE-PLAN-v0.7.0-pm.md handoff/SA-214-merge-platform.md handoff/SA-214-verify-fail.md——請 git checkout <merge-base> -- handoff/ 還原後重推

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-180` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
