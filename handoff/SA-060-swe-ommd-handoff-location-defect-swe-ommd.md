**Task ID:** SA-060-swe-ommd-handoff-location-defect-swe-ommd
**From:** ommd-watch (monitoring)
**To:** swe-N
**Assignee:** swe-N (the agent currently working on SA-060-swe-ommd-handoff-location-defect-swe-ommd)
**Background:** Continuous monitoring of swe-ommd agent every 3 minutes as per /home/ubuntu/Workspace/oh-my-moda/handoff/OMMD-WATCH-monitor.md. The agent was idle for 11 minutes on SA-205 task, so we are assigning a new trial task.
**Scope:** Fix the handoff file placement logic for SA-060-swe-ommd-handoff-location-defect (In Progress task) to ensure handoff files are written to the repository root handoff/ directory.
**Acceptance Criteria:** 
- After fix, ommd agent writes handoff files to /home/ubuntu/Workspace/oh-my-moda/handoff/ directory when given a relative path starting with "handoff/"
- Verify by checking that handoff files created during task execution appear in the repository root handoff/ directory
- No handoff files should be created in worktree-internal handoff/ directories
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-060-swe-ommd-handoff-location-defect-swe-ommd/oh-my-moda
**Steps:** 
1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates/oh-my-moda-agent/src/tool/write.rs to understand file writing logic
2. Similarly inspect edit.rs, fs.rs, bash.rs, agent.rs for file writing paths
3. Identify where path normalization should be added to redirect handoff/ paths to repository root
4. Implement fix: when a file path starts with "handoff/", resolve it relative to the git repository root (found by searching for .git directory)
5. Test by attempting to write a handoff file and verifying it appears in the correct location
6. Bash: cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-060-swe-ommd-handoff-location-defect-swe-ommd/oh-my-moda && cargo check --workspace
7. 若 cargo check 通過，則 git add 自己改的檔案並 commit，訊息以 `SA-060-swe-ommd-handoff-location-defect-swe-ommd:` 開頭。
8. 重複步驟 1-7，直到實作完成並符合驗收條件。
**Notes:** 試跑：做到哪算哪；只改本 worktree、cargo check、commit 到自己的分支；不寫合併單、不改 backlog／changelog、不通知 platform。