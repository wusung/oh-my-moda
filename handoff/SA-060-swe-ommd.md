**Task ID:** SA-060-swe-ommd
**From:** ommd-watch (monitoring)
**To:** swe-N
**Assignee:** swe-N (the agent that will work on SA-060-swe-ommd)
**Background:** Trial task assigned during idle handling of swe-ommd (SA-220-swe-ommd was idle for over 10 minutes). No new version available, so dispatched next trial task.
**Scope:** 實作 REQ-060-ultrareview.md：ultrareview 命令用於執行雲端託管的多代理程式碼審查，針對當前分支（或 PR 編號 / 基礎分支）並印出審查結果。
**Acceptance Criteria:** 
- Follow the requirements in REQ-060-ultrareview.md.
- Implement ultrareview command and related logic.
- Ensure compatibility with existing ommd functionality.
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-060-swe-ommd/oh-my-moda
**Steps:** 
1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-060-ultrareview.md to understand the requirement.
2. Edit /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/src/main.rs or relevant files to add ultrareview support.
3. Bash: cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-060-swe-ommd/oh-my-moda && cargo check --workspace
4. 若 cargo check 通過，則 git add 自己改的檔案並 commit，訊息以 `SA-060-swe-ommd:` 開頭。
5. 重複步驟 1-4，直到實作完成並符合驗收條件。
**Notes:** 試跑：做到哪算哪；只改本 worktree、cargo check、commit 到自己的分支；不寫合併單、不改 backlog／changelog、不通知 platform.