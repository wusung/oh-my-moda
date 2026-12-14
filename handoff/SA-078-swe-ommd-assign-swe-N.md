**Task ID:** SA-078-swe-ommd-assign-swe-N
**From:** pm (wD:pW)
**To:** lead (wD:pT)
**Assignee:** lead
**Background:** The ommd agent is exhibiting a session/task mismatch where the session file indicates one task but the agent is actually working on a different task. This has been logged as defect D-027 in the backlog. The PM has logged the defect in backlog as requested by triage.
**Scope:** Assign a swe-N to fix the ommd session/task tracking mechanism to prevent cross-worktree operations.
**Acceptance Criteria:** 
- A swe-N is assigned to work on fixing the ommd session/task tracking
- The assigned swe-N creates a worktree for this task
- The swe-N will investigate and fix the session/task tracking mechanism
**Artifact Location:** 
- Defect entry in backlog: oh-my-moda/docs/requirements/backlog.md (D-027)
- ommd session management code: oh-my-moda/crates/oh-my-moda-agent/src/session.rs
**Steps:**
1. Review the defect D-027 logged in backlog: "SA-078-swe-ommd session/task 不匹配：session 檔案顯示 task=SA-078-swe-ommd 但實際工作目錄為 SA-205-swe-ommd"
2. Assign an available swe-N to work on this defect (following swe-N allocation rules: max 4 simultaneous instances)
3. Have the assigned swe-N create a worktree from main: `git -C /home/ubuntu/Workspace/oh-my-moda worktree add -b <TaskID>-swe-N /home/ubuntu/Workspace/oh-my-moda-wt/<TaskID>-swe-N main` where TaskID is SA-078-swe-ommd-session-mismatch-fix
4. Have the swe-N execute the fix handoff: `herdr agent prompt <swe-N-pane-id> "請執行 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-078-swe-ommd-session-mismatch-fix.md"`
**Notes:**
- This follows the standard workflow where PM logs defects and lead assigns swe-N to fix them
- The swe-N should follow AGENTS.md §4.1 for proper tool usage
- The swe-N should only modify their own worktree, not the main working tree