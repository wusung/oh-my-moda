**Task ID:** SA-204-session-mismatch
**From:** triage
**To:** PM
**Assignee:** PM
**Background:** The ommd agent in swe-ommd tab shows a session/task mismatch where the session file indicates task=SA-001-swe-ommd but the agent is actually working in SA-204-swe-ommd directory.
**Scope:** Investigate and fix the session management issue in ommd where the session file is not updated when changing worktasks.
**Acceptance Criteria:** 
- Session file (.swe-ommd-session) accurately reflects the current working task/directory
- When ommd switches tasks, the session file is properly updated
- No more session/task mismatches reported in ommd-watch.md
**Artifact Location:** 
- Session file: /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.swe-ommd-session
- ommd agent working directory: /home/ubuntu/Workspace/oh-my-moda-wt/SA-204-swe-ommd/oh-my-moda
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.swe-ommd-session
2. Read /home/ubuntu/Workspace/oh-my-moda-wt/SA-204-swe-ommd/oh-my-moda to confirm current work
3. Investigate ommd session management code to understand why session file isn't updated
4. Log this as a defect in the backlog with appropriate priority
**Notes:** This issue was observed in ommd-watch.md at 2026-12-07 14:26:25 where agent.get showed cwd=SA-204 but session showed task=SA-001-swe-ommd.