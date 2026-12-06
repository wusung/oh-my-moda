**Task ID:** SA-206-list-models-handoff
**From:** sa
**To:** pm
**Assignee:** pm
**Background:** 巡邏任務：研究 Claude Code 功能，識別缺失的 REQ 檔案，創建新的 REQ 檔案，更新 README 表格，並通知 PM。
**Scope:** 為 --list-models 旗標創建新的 REQ 檔案 (REQ-206-list-models.md)，因為此功能在 ommd --help 中有描述但在 README 中尚未註冊。
**Acceptance Criteria:** 
- REQ-206-list-models.md 檔案已創建於 docs/requirements/sa/ 目錄中
- README.md 表格中已添加模型列表 (--list-models) 條目，指向 REQ-206-list-models.md
- 更新後的 README 已提交到 repository
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-206-list-models.md
**Steps:**
1. <bash>ls -la /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-206-list-models.md</bash>
2. <bash>grep -n '模型列表 (--list-models)' /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/README.md</bash>
3. <bash>git -C /home/ubuntu/Workspace/oh-my-moda add /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-206-list-models.md</bash>
4. <bash>git -C /home/ubuntu/Workspace/oh-my-moda add /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/README.md</bash>
5. <bash>git -C /home/ubuntu/Workspace/oh-my-moda commit -m "docs: 添加 --list-models 旗標的 REQ 參考到 README 및創建 REQ-206-list-models.md"</bash>
**Notes:**
- 已確認 REQ-206-list-models.md 檔案存在於 docs/requirements/sa/ 目錄中
- 此更新使得 README 中所有功能區都有對應的 REQ 檔案參考