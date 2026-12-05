**Task ID:** SA-101
**From:** SA
**To:** PM
**Assignee:** PM
**Background:** SA角色負責分析 Claude Code 功能並撰寫需求文件（REQ）。經過巡邏發現 `gateway` 指令缺少對應的 REQ 文件。
**Scope:** 新增 `gateway` 指令的需求文件，包含功能說明、Claude Code 行為、使用者故事、功能需求、非功能需求、驗收條件、相依、建議里程碑和開放問題。
**Acceptance Criteria:** REQ 文件已創建且格式符合標準，README 表格已更新對應條目。
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-101-gateway-command.md
**Steps:** 
1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/README.md 確認現有內容
2. Write /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-101-gateway-command.md 創建 REQ 文件
3. Edit /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/README.md 新增表格行
4. Bash: git add docs/requirements/sa/REQ-101-gateway-command.md docs/requirements/sa/README.md
5. Bash: git commit -m "SA: 新增 REQ-101-gateway-command，README 總表補一行"
6. Bash: git push origin main
**Notes:** REQ 文件已參考官方 Claude Code 文件中關於 `gateway` 指令的描述撰寫。