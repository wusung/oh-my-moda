**Task ID:** SA-039
**From:** SA
**To:** PM
**Assignee:** PM
**Background:** SA角色負責分析 Claude Code 功能並撰寫需求文件（REQ）。經過巡邏發現 `--forward-subagent-text` 選項的描述需要更新，將「需進一步確認」替換為官方文件的準確描述。
**Scope:** 更新 `/forward-subagent-text` 選項的需求文件，並更新 README 表格中的確認說明。
**Acceptance Criteria:** REQ 文件已更新且格式符合標準，README 表格已更新對應條目。
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-039-forward-subagent-text.md
**Steps:** 
1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/README.md 確認現有內容
2. Write /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-039-forward-subagent-text.md 更新 REQ 文件
3. Edit /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/README.md 更新表格行
4. Bash: git add docs/requirements/sa/REQ-039-forward-subagent-text.md docs/requirements/sa/README.md
5. Bash: git commit -m "SA: 新增 REQ-039-forward-subagent-text，更新 README 確認說明"
6. Bash: git push origin main
**Notes:** REQ 文件已參考官方 Claude Code 文件中關於 `--forward-subagent-text` 選項的描述撰寫。