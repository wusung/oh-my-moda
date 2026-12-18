**Task ID:** SA-099
**來源：** 任務分支 `SA-099-swe-20261693` 的 PR #316 CI FAIL（run 50222479128）（head 0b753adb9152e8c597145bbb5a1f3d5f6c73d845），PR https://github.com/wusung/oh-my-moda/pull/316
**失敗項目**：CI FAIL（run 50222479128）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 50222479128 job=lint

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-099` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
