**Task ID:** SA-206-swe-ommd
**From:** ommd-watch (monitoring)
**To:** swe-N
**Assignee:** swe-N (the agent that will work on SA-206-swe-ommd)
**Background:** Trial task assigned during idle handling of swe-ommd (previous task was idle for over 10 minutes). No new version available, so dispatched next trial task.
**Scope:** 實作 REQ-107-vscode-insiders.md：VS Code 程式碼內建提供直接使用內建程式碼編輯功能而無需安裝外部編輯器的能力，使得 Claude Code 在受限環境中仍能提供完整的程式碼編輯體驗。
**Acceptance Criteria:** 
- Follow the requirements in REQ-107-vscode-insiders.md.
- Implement VS Code insiders support and related logic.
- Ensure compatibility with existing ommd functionality.
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-206-swe-ommd/oh-my-moda
**Steps:** 
1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-107-vscode-insiders.md to understand the requirement.
2. Edit /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/src/main.rs or relevant files to add VS Code insiders support.
3. Bash: cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-206-swe-ommd/oh-my-moda && cargo check --workspace
4. 若 cargo check 通過，則 git add 自己改的檔案並 commit，訊息以 `SA-206-swe-ommd:` 開頭。
5. 重複步驟 1-4，直到實作完成並符合驗收條件。
**Notes:** 試跑：做到哪算哪；只改本 worktree、cargo check、commit 到自己的分支；不寫合併單、不改 backlog／changelog、不通知 platform.