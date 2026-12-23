**Task ID:** D-236
**來源：** 任務分支 `D-236-swe-20262360` 的 PR #751 CI FAIL（run 51450442063）（head 95d9361d1a327f9ea91a37ad0ec4a0cc0f267b84），PR https://github.com/wusung/oh-my-moda/pull/751
**失敗項目**：CI FAIL（run 51450442063）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 2 d236_live_position::a_nearly_full_dialogue_scrolls_without_residue,d236_live_position::reply_stays_below_the_user_message run=51450442063 base=51444412179

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-236` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
