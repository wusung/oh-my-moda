**Task ID:** D-021
**來源：** 任務分支 `D-021-swe-20261870` 的 PR #412 CI FAIL（run 50516328430）（head 9496edeb17994131a36c20612752eed20cf7add4），PR https://github.com/wusung/oh-my-moda/pull/412
**失敗項目**：CI FAIL（run 50516328430）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 50516328430 job=lint

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-021` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
