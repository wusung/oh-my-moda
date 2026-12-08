**Task ID:** SA-205-swe-ommd
**From:** ommd-watch (monitoring)
**To:** swe-N
**Assignee:** swe-N (the agent currently working on SA-205-swe-ommd)
**Background:** Trial task assigned during idle handling of swe-ommd (D-025-swe-ommd was idle for over 10 minutes). No new version available, so dispatched next trial task.
**Scope:** Implement Device code flow authentication (REQ-101) to allow ommd to authenticate in browser-less or input-constrained environments.
**Acceptance Criteria:** 
- Follow the requirements in REQ-101-device-code-flow.md.
- Implement --device-code-flow flag and related logic.
- Ensure compatibility with existing authentication flows.
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-205-swe-ommd/oh-my-moda
**Steps:** 
1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-101-device-code-flow.md to understand the requirement.
2. Edit /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/src/main.rs or relevant files to add device code flow support.
3. Bash: cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-205-swe-ommd/oh-my-moda && cargo check --workspace
4. 若 cargo check 通過，則 git add 自己改的檔案並 commit，訊息以 `SA-205-swe-ommd:` 開頭。
5. 重複步驟 1-4，直到實作完成並符合驗收條件。
**Notes:** 試跑：做到哪算哪；只改本 worktree、cargo check、commit 到自己的分支；不寫合併單、不改 backlog／changelog、不通知 platform.