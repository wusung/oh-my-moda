**Task ID:** D-214
**來源：** 任務分支 `D-214-swe-20262355` 的 PR #744 CI FAIL（run 51388672012）（head 8fbf647e147606b3a725460b176c255af2b126c8），PR https://github.com/wusung/oh-my-moda/pull/744
**失敗項目**：CI FAIL（run 51388672012）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 1 d214_live_reply::received_text_survives_interrupts_and_errors run=51388672012 base=51384546750

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-214` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
