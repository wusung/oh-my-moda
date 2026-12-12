**Task ID:** SA-061-swe-ommd
**From:** ommd-watch (monitoring)
**To:** swe-N
**Assignee:** swe-N (the agent that will work on SA-061-swe-ommd)
**Background:** Trial task assigned during idle handling of swe-ommd (SA-060-swe-ommd was idle for over 10 minutes). No new version available, so dispatched next trial task.
**Scope:** 實作 REQ-061-fork-session.md：`--fork-session` 旗標搭配 `--resume` 或 `--continue` 使用時，在恢復工作階段（session）的同時建立一個新的 session ID，而不沿用原會話的 ID。原會話維持不變，新會話完整繼承原會話的對話歷史，之後兩個會話各自獨立演進。
**Acceptance Criteria:** 
- Follow the requirements in REQ-061-fork-session.md.
- Implement --fork-session flag and related logic.
- Ensure compatibility with existing authentication flows.
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-061-swe-ommd/oh-my-moda
**Steps:** 
1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-061-fork-session.md to understand the requirement.
2. Edit /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/src/main.rs or relevant files to add fork session support.
3. Bash: cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-061-swe-ommd/oh-my-moda && cargo check --workspace
4. 若 cargo check 通過，則 git add 自己改的檔案並 commit，訊息以 `SA-061-swe-ommd:` 開頭。
5. 重複步驟 1-4，直到實作完成並符合驗收條件。
**Notes:** 試跑：做到哪算哪；只改本 worktree、cargo check、commit 到自己的分支；不寫合併單、不改 backlog／changelog、不通知 platform.