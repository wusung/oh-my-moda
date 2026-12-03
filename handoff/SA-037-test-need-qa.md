**Task ID:** SA-037
**From:** test-1 (wD:p2Q)
**To:** lead (wD:pT)
**Assignee:** lead
**Background:** 測試 PASS，需將結果送至 QA 進行審核。但目前工作區缺少 qa-1 (pane wD:p0)。
**Scope:** 請 lead 建立新的 qa-1 實例 (herdr tab create --workspace wD --label qa-1 --cwd /home/ubuntu/Workspace/oh-my-moda/oh-my-omda) 並在建立後執行 `herdr agent prompt <new_qa_pane> "/home/ubuntu/Workspace/oh-my-moda/handoff/SA-037-test-to-qa.md"`。
**Acceptance Criteria:** 新 qa-1 pane 存在且收到測試 PASS 交接單。