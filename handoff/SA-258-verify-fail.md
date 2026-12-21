**Task ID:** SA-258
**來源：** 任務分支 `SA-258-swe-20262135` 的 PR #565 CI FAIL（run 50715782102）（head db508f3bd54e12504c2407722ca431c9f557526f），PR https://github.com/wusung/oh-my-moda/pull/565
**失敗項目**：CI FAIL（run 50715782102）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 50715782102 job=lint

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-258` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
