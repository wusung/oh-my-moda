**Task ID:** SA-206
**From:** SA
**To:** PM
**Assignee:** PM
**Background:** 巡邏任務：研究 Claude Code 功能，識別缺失的 REQ 檔案，創建新的 REQ 檔案，更新 README 表格，並通知 PM
**Scope:** 建立 REQ-206-list-models.md 檔案以文檔化 --list-models 旗標，並更新 README.md 表格以包含此 REQ 參考
**Acceptance Criteria:** 
- REQ-206-list-models.md 檔案已創建並遵循 T-012 格式
- README.md 表格已更新以包含 --list-models 旗標的 REQ-206-list-models.md 參考
- 所有變更已提交至 git 倉庫
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-206-list-models-handoff.md
**Steps:** 
1. Bash：ommd --help </dev/null 2>&1 | head -100 取得 ommd --help 輸出以識所有旗標
2. Bash：提取所有旗標名稱並與現有 REQ 檔案進行比較以識別缺失的文檔
3. Read：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/README.md 以了解表格結構
4. Write：創建 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-206-list-models.md 遵循 T-012 格式
5. Edit：在 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/README.md 中的模型選擇條目後插入 --list-models 旗標的表格行
6. Bash：執行 git add 和 git commit 以提交所有變更
**Notes:** 此任務是巡邏任務的一部分，系統地識別和文檔化 ommd 中缺失的 Claude Code 功能
