**Task ID:** SA-205-swe-ommd-session-task-mismatch-defect-swe-ommd
**From:** Coordinator (OMMD-WATCH)
**To:** swe-N
**Assignee:** swe-N (the agent currently working on SA-205-swe-ommd-session-task-mismatch-defect-swe-ommd)
**Background:** The swe-ommd agent session file shows task=SA-205-swe-ommd and cwd points to SA-205 worktree, but the ommd pane (wD:pDM) is actually located in SA-060-swe-ommd worktree. Additionally, the ommd process is running with --name SA-060-swe-ommd parameter, indicating the agent is actually executing SA-060 task (ultrareview). This session/task mismatch violates the expectation that the session file should accurately reflect the current work being done by the ommd agent.
**Scope:** Investigate and resolve the session/task tracking issue (e.g., fix ommd's session file updating mechanism when switching tasks or when processing command line arguments).
**Acceptance Criteria:** 
- After fix, session file (.swe-ommd-session) accurately reflects the ommd agent's actual work (task and cwd match the worktree and ommd process name)
- Verify by checking that session shows task=SA-205-swe-ommd when ommd is working on SA-205 task, and updates correctly when switching tasks
- No session/task mismatch observed in OMMD-WATCH logs
**Artifact Location:** 
- Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-205-swe-ommd/oh-my-moda (will be created by swe-ommd-start.sh)
- Session file: /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.swe-ommd-session
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.swe-ommd-session to confirm current session shows task=SA-205-swe-ommd
2. Verify ommd agent pane wD:pDM shows it's in SA-060-swe-ommd worktree (current mismatch)
3. Check OMMD-WATCH log for evidence of ommd process running with --name SA-060-swe-ommd parameter
4. Log this defect in backlog with Source=defect (if not already)
5. Assign swe-N to investigate and resolve the session/task mismatch (determine root cause and fix ommd's session tracking and command line argument handling)
6. Inspect ommd source code for session file updating logic (e.g., in ommd/src/main.rs, session.rs)
7. Identify where session file should be updated when task changes or command line arguments are processed
8. Implement fix: ensure session file is updated to reflect the actual task and worktree when ommd starts with a specific task name
9. Test by running ommd with --name SA-205-swe-ommd and verifying session file shows task=SA-205-swe-ommd and cwd points to SA-205 worktree
10. Bash: cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-205-swe-ommd/oh-my-moda && cargo check --workspace
11. 若 cargo check 通過，則 git add 自己改的檔案並 commit，訊息以 `SA-205-swe-ommd-session-task-mismatch-defect-swe-ommd:` 開頭。
12. 重複步驟 6-11，直到實作完成並符合驗收條件。
**Notes:** 試跑：做到哪算哪；只改本 worktree、cargo check、commit 到自己的分支；不寫合併單、不改 backlog／changelog、不通知 platform。