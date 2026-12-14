**Task ID:** SA-215
**來源：** 任務分支 `SA-215-swe-20261313` 的 PR #116 CI FAIL（run 49165386324）（head 5afe8fc9c8e910b9458d4ab541cc5ba302590d4e），PR https://github.com/wusung/oh-my-moda/pull/116
**失敗項目**：CI FAIL（run 49165386324）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 49165386324 job=lint

**建議修正點**：在原分支修正、commit（不在本機編譯，build／test 由 CI 判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-215` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
