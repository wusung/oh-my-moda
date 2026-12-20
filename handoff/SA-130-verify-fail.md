**Task ID:** SA-130
**來源：** 任務分支 `SA-130-swe-20262082` 的 PR #541 CI FAIL（run 50665973765）（head 4a18954180a0b55718d715a64a2ba6188563d804），PR https://github.com/wusung/oh-my-moda/pull/541
**失敗項目**：CI FAIL（run 50665973765）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 50665973765 job=lint

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-130` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
