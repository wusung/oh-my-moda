**Task ID:** SA-205-swe-ommd-uncommitted-changes-assign-swe-N
**From:** pm (wD:pW)
**To:** lead (wD:pT)
**Assignee:** lead
**Background:** The SA-205-swe-ommd worktree has uncommitted changes (main.rs modified, device_code_flow.rs untracked). This violates the expectation that worktrees should be clean when not actively being worked on, and may indicate leftover changes from prior ommd agent activity (possibly cross-tree writes). This has been logged as defect SA-205-swe-ommd-uncommitted-changes-defect in the backlog.
**Scope:** Assign a swe-N to investigate and resolve the uncommitted changes in SA-205 worktree (determine if changes should be committed to SA-205 branch or discarded)
**Acceptance Criteria:** 
- A swe-N is assigned to work on resolving the uncommitted changes in SA-205 worktree
- The assigned swe-N executes the fix handoff: `herdr agent prompt <swe-N-pane-id> "請執行 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-205-swe-ommd-uncommitted-changes-fix.md"`
**Artifact Location:** 
- Defect entry in backlog: oh-my-moda/oh-my-moda/docs/requirements/backlog.md (SA-205-swe-ommd-uncommitted-changes-defect)
- SA-205 worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-205-swe-ommd/oh-my-moda
**Steps:**
1. Review the defect SA-205-swe-ommd-uncommitted-changes-defect logged in backlog: "SA-205-swe-ommd worktree has uncommitted changes (main.rs modified, device_code_flow.rs untracked)"
2. Assign an available swe-N to work on this defect (following swe-N allocation rules: max 4 simultaneous instances)
3. Have the assigned swe-N create a worktree for this task: `git -C /home/ubuntu/Workspace/oh-my-moda worktree add -b <TaskID>-swe-N /home/ubuntu/Workspace/oh-my-moda-wt/<TaskID>-swe-N main` where TaskID is SA-205-swe-ommd-uncommitted-changes-fix
4. Have the swe-N execute the fix handoff: `herdr agent prompt <swe-N-pane-id> "請執行 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-205-swe-ommd-uncommitted-changes-fix.md"`
**Notes:**
- This follows the standard workflow where PM logs defects and lead assigns swe-N to fix them
- The swe-N should follow AGENTS.md §4.1 for proper tool usage
- The swe-N should either commit the changes to an appropriate branch or discard them to clean the worktree