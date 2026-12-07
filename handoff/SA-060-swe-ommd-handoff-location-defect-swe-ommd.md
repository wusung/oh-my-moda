**Task ID:** SA-060-swe-ommd-handoff-location-defect-swe-ommd
**From:** Coordinator (OMMD-WATCH)
**To:** swe-N
**Assignee:** swe-N (the agent currently working on SA-060-swe-ommd-handoff-location-defect-swe-ommd)
**Background:** The swe-ommd agent is writing handoff files to worktree-internal handoff/ directories (e.g., /home/ubuntu/Workspace/oh-my-moda-wt/SA-060-swe-ommd/oh-my-moda/handoff/) instead of the repository root handoff/ directory, violating AGENTS.md §4.1 B.7 and the handoff mechanism which requires handoff files to be stored in the project root handoff/ directory.
**Scope:** Fix the ommd agent's handoff file placement logic to ensure all handoff/*.md files are written to the repository root handoff/ directory, regardless of the current working directory.
**Acceptance Criteria:** 
- After fix, ommd agent writes handoff files to /home/ubuntu/Workspace/oh-my-moda/handoff/ directory when given a relative path starting with "handoff/"
- Verify by checking that handoff files created during task execution appear in the repository root handoff/ directory
- No handoff files should be created in worktree-internal handoff/ directories
**Artifact Location:** 
- Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-060-swe-ommd-handoff-location-defect-swe-ommd/oh-my-moda
- Session file: /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.swe-ommd-session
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
