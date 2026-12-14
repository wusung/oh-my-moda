**Task ID:** SA-248
**來源：** 任務分支 `SA-248-swe-20261252` 的 PR #79 CI FAIL（run 48966603718）（head 30b798891f035071410153457d9c2f04329a6a92），PR https://github.com/wusung/oh-my-moda/pull/79
**失敗項目**：CI FAIL（run 48966603718）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 1 oh_my_moda_agent::core_system_prompt::tests::core_system_prompt_uses_concise_direct_professional_tone run=48966603718 base=48898021293

**建議修正點**：在原分支修正、commit（不在本機編譯，build／test 由 CI 判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-248` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
