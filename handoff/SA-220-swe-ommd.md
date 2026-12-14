**Task ID:** SA-220-swe-ommd
**From:** ommd-watch (monitoring)
**To:** swe-N
**Assignee:** swe-N (the agent that will work on SA-220-swe-ommd)
**Background:** Trial task assigned during idle handling of swe-ommd (SA-205-swe-ommd was idle for over 10 minutes). No new version available, so dispatched next trial task.
**Scope:** 實作 REQ-004-hooks.md：hooks 系統允許用戶在 Claude Code 執行週期的特定點註冊自定義腳本或命令，以實現自動化、擴充功能或整合外部系統。
**Acceptance Criteria:** 
- Follow the requirements in REQ-004-hooks.md.
- Implement hook registration and triggering mechanism.
- Ensure compatibility with existing ommd functionality.
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-220-swe-ommd/oh-my-moda
**Steps:** 
1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-004-hooks.md to understand the requirement.
2. Edit /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/src/main.rs or relevant files to add hook support.
3. Bash: cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-220-swe-ommd/oh-my-moda && cargo check --workspace
4. 若 cargo check 通過，則 git add 自己改的檔案並 commit，訊息以 `SA-220-swe-ommd:` 開頭。
5. 重複步驟 1-4，直到實作完成並符合驗收條件。
**Notes:** 試跑：做到哪算哪；只改本 worktree、cargo check、commit 到自己的分支；不寫合併單、不改 backlog／changelog、不通知 platform.