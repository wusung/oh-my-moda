**Task ID:** SA-060-swe-ommd-session-task-mismatch-defect
**From:** triage (wD:pF8)
**To:** pm (wD:pW)
**Assignee:** PM
**Background:** The swe-ommd agent session file shows task=SA-205-swe-ommd and cwd points to SA-205 worktree, but the ommd pane (wD:pDM) is actually located in SA-060-swe-ommd worktree. This session/task mismatch violates the expectation that the session file should accurately reflect the current work being done by the ommd agent.
**Scope:** Log this defect in backlog with Source=defect so PM can assign swe-N to investigate and resolve the session/task tracking issue (e.g., fix ommd's session file updating mechanism when switching tasks).
**Acceptance Criteria:** 
- Defect logged in backlog with Source=defect
- PM assigns swe-N to investigate and resolve the session/task mismatch
**Artifact Location:** 
- Session file: /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.swe-ommd-session (shows task=SA-205-swe-ommd, cwd=SA-205 worktree)
- ommd pane location: wD:pDM in /home/ubuntu/Workspace/oh-my-moda-wt/SA-060-swe-ommd/oh-my-moda
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.swe-ommd-session to confirm session shows task=SA-205-swe-ommd
2. Verify ommd agent pane wD:pDM shows it's in SA-060-swe-ommd worktree
3. Log this defect in backlog with Source=defect
4. Assign swe-N to investigate and resolve the session/task mismatch (determine root cause and fix ommd's session tracking)
**Notes:** This defect affects task tracking and may lead to confusion about what work is actually being done. Similar issues have been seen in previous tasks.