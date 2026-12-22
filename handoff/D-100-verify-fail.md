**Task ID:** D-100
**來源：** 任務分支 `D-100-swe-20262085` 的 PR #542 CI FAIL（run 50669820088）（head bff47c488f8a8afb8011ca3a49c4df11550a70f9），PR https://github.com/wusung/oh-my-moda/pull/542
**失敗項目**：CI FAIL（run 50669820088）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 50669820088 job=lint

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-100` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
