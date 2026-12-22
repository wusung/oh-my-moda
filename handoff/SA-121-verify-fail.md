**Task ID:** SA-121
**來源：** 任務分支 `SA-121-swe-20261825` 的 PR #388 CI FAIL（run 50474895658）（head 53f557b498eccccfe3dc6465915fdc6ac89b55de），PR https://github.com/wusung/oh-my-moda/pull/388
**失敗項目**：CI FAIL（run 50474895658）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 50474895658 job=lint

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-121` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
