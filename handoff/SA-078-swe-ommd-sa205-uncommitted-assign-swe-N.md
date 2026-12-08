**Task ID:** SA-078-swe-ommd-sa205-uncommitted-assign-swe-N
**From:** pm (wD:pW)
**To:** lead (wD:pT)
**Assignee:** lead
**Background:** The SA-205-swe-ommd worktree has uncommitted changes (main.rs modified, device_code_flow.rs added) after its branch was merged into main (as indicated by OMMD-WATCH). This violates the expectation that worktrees should be clean after merging, as leftover uncommitted changes may cause confusion and potential cross-worktree issues. This has been logged as defect D-029 in the backlog.
**Scope:** Assign a swe-N to clean up the SA-205 worktree (either commit changes to appropriate branch or discard) and ensure worktree is clean.
**Acceptance Criteria:** 
- A swe-N is assigned to work on cleaning up the SA-205 worktree
- The assigned swe-N executes the cleanup handoff: `herdr agent prompt <swe-N-pane-id> "請執行 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-078-swe-ommd-sa205-uncommitted-fix.md"`
**Artifact Location:** 
- Defect entry in backlog: oh-my-moda/docs/requirements/backlog.md (D-029)
- SA-205 worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-205-swe-ommd/oh-my-moda
**Steps:**
1. Review the defect D-029 logged in backlog: "SA-205-swe-ommd worktree has uncommitted changes after merge: main.rs modified, device_code_flow.rs added"
2. Assign an available swe-N to work on this defect (following swe-N allocation rules: max 4 simultaneous instances)
3. Have the assigned swe-N create a worktree for this task: `git -C /home/ubuntu/Workspace/oh-my-moda worktree add -b <TaskID>-swe-N /home/ubuntu/Workspace/oh-my-moda-wt/<TaskID>-swe-N main` where TaskID is SA-078-swe-ommd-sa205-uncommitted-fix
4. Have the swe-N execute the fix handoff: `herdr agent prompt <swe-N-pane-id> "請執行 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-078-swe-ommd-sa205-uncommitted-fix.md"`
**Notes:**
- This follows the standard workflow where PM logs defects and lead assigns swe-N to fix them
- The swe-N should follow AGENTS.md §4.1 for proper tool usage
- The swe-N should either commit the changes to an appropriate branch or discard them to clean the worktree