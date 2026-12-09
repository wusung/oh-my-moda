**Task ID:** SA-078-swe-ommd-cross-worktree-write-assign-swe-N
**From:** pm (wD:pW)
**To:** lead (wD:pT)
**Assignee:** lead
**Background:** The ommd agent in SA-078-swe-ommd worktree is performing write operations on files in the SA-205-swe-ommd worktree, violating AGENTS.md Git Worktree §1 which requires swe to work only in their own worktree. This has been logged as defect D-028 in the backlog.
**Scope:** Assign a swe-N to fix the ommd worktree isolation mechanism to prevent cross-worktree operations.
**Acceptance Criteria:** 
- A swe-N is assigned to work on fixing the ommd worktree isolation
- The assigned swe-N creates a worktree for this task
- The swe-N will investigate and fix the worktree isolation mechanism
**Artifact Location:** 
- Defect entry in backlog: oh-my-moda/docs/requirements/backlog.md (D-028)
- ommd worktree isolation code: Needs investigation (likely in session management or worktree handling)
**Steps:**
1. Review the defect D-028 logged in backlog: "SA-078-swe-ommd 跨工作樹寫入：agent 在 SA-078-swe-ommd worktree 但寫入 SA-205-swe-ommd worktree 檔案（main.rs、device_code_flow.rs），違反 AGENTS.md Git Worktree §1"
2. Assign an available swe-N to work on this defect (following swe-N allocation rules: max 4 simultaneous instances)
3. Have the assigned swe-N create a worktree from main: `git -C /home/ubuntu/Workspace/oh-my-moda worktree add -b <TaskID>-swe-N /home/ubuntu/Workspace/oh-my-moda-wt/<TaskID>-swe-N main` where TaskID is SA-078-swe-ommd-cross-worktree-write-fix
4. Have the swe-N execute the fix handoff: `herdr agent prompt <swe-N-pane-id> "請執行 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-078-swe-ommd-cross-worktree-write-fix.md"`
**Notes:**
- This follows the standard workflow where PM logs defects and lead assigns swe-N to fix them
- The swe-N should follow AGENTS.md §4.1 for proper tool usage
- The swe-N should only modify their own worktree, not the main working tree