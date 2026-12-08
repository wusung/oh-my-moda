**Task ID:** SA-206-swe-ommd-task-mismatch-defect
**From:** triage (wD:pF8)
**To:** pm (wD:pW)
**Assignee:** PM
**Background:** The swe-ommd agent session file shows task=SA-206-swe-ommd and cwd points to SA-206 worktree, but the user reported that the requested task was SA-060 or SA-204 (task mismatch). This violates the expectation that the swe-ommd agent should work on the assigned task. The agent may be confused or the task dispatch mechanism may have failed.
**Scope:** Log this defect in backlog with Source=defect so PM can assign swe-N to investigate and resolve the task mismatch (e.g., clarify task, reassign, or fix ommd's task tracking).
**Acceptance Criteria:** 
- Defect logged in backlog with Source=defect
- PM assigns swe-N to investigate and resolve the task mismatch
**Artifact Location:** 
- Session file: /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.swe-ommd-session (shows task=SA-206-swe-ommd)
- Evidence of user request: user message indicating requested SA-060 or SA-204
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.swe-ommd-session to confirm session shows task=SA-206-swe-ommd
2. Verify user message or handoff records indicating requested task was SA-060 or SA-204
3. Log this defect in backlog with Source=defect
4. Assign swe-N to investigate and resolve the task mismatch (determine correct task and ensure ommd agent works on it)
**Notes:** This defect affects task tracking and may lead to work being done on wrong tasks.