**Task ID:** SA-208-swe-ommd
**From:** ommd-watch (monitoring)
**To:** swe-N
**Assignee:** swe-N (the agent that will work on SA-208-swe-ommd)
**Background:** Trial task assigned during idle handling of swe-ommd (previous task was idle for over 10 minutes). No new version available, so dispatched next trial task.
**Scope:** 實作 REQ-104-jupyter-kernel.md：Jupyter 整合提供 Claude Code 與 Jupyter notebook 環境的互操作能力，使得 AI 能夠安裝 Jupyter 核心、啟動 notebook 伺服器、執行單元格程式碼及獲取即時輸出。
**Acceptance Criteria:** 
- Follow the requirements in REQ-104-jupyter-kernel.md.
- Implement Jupyter kernel support and related logic.
- Ensure compatibility with existing ommd functionality.
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-208-swe-ommd/oh-my-moda
**Steps:** 
1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-104-jupyter-kernel.md to understand the requirement.
2. Edit /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/src/main.rs or relevant files to add Jupyter kernel support.
3. Bash: cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-208-swe-ommd/oh-my-moda && cargo check --workspace
4. 若 cargo check 通過，則 git add 自己改的檔案並 commit，訊息以 `SA-208-swe-ommd:` 開頭。
5. 重複步驟 1-4，直到實作完成並符合驗收條件。
**Notes:** 試跑：做到哪算哪；只改本 worktree、cargo check、commit 到自己的分支；不寫合併單、不改 backlog／changelog、不通知 platform.
