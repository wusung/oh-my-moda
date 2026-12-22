**Task ID:** D-030
**來源：** 任務分支 `D-030-swe-20261856` 的 PR #404 CI FAIL（run 50503647254）（head 28097c3f7b43b750e40a77c90415293710339540），PR https://github.com/wusung/oh-my-moda/pull/404
**失敗項目**：CI FAIL（run 50503647254）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 50503647254 job=lint

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-030` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
