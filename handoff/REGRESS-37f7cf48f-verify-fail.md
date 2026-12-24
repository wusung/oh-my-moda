**Task ID:** REGRESS-37f7cf48f
**來源：** 任務分支 `REGRESS-37f7cf48f-rel-swe-20262407` 的 PR #806 CI FAIL（run 51631767920）（head b648f48891451f66f448626f72bf4ba704bacb3f），PR https://github.com/wusung/oh-my-moda/pull/806
**失敗項目**：CI FAIL（run 51631767920）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 2 d249_exit_modes::auto_keeps_changes_unless_the_review_allows,d249_exit_modes::the_same_call_discards_when_approved run=51631767920 base=51608381359

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open REGRESS-37f7cf48f` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
