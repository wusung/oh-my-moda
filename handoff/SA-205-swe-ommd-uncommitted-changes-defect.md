**Task ID:** SA-205-swe-ommd-uncommitted-changes-defect
**From:** triage (wD:pF8)
**To:** pm (wD:pW)
**Assignee:** PM
**Background:** The SA-205-swe-ommd worktree has uncommitted changes (main.rs modified, device_code_flow.rs untracked). This violates the expectation that worktrees should be clean when not actively being worked on, and may indicate leftover changes from prior ommd agent activity (possibly cross-tree writes). The current swe-ommd agent is working on SA-206-swe-ommd per session file.
**Scope:** Log this defect in backlog with Source=defect so PM can assign swe-N to investigate and resolve (either commit the changes if they belong to SA-205, or discard them if they are mistakes).
**Acceptance Criteria:** 
- Defect logged in backlog with Source=defect
- PM assigns swe-N to investigate and resolve the uncommitted changes in SA-205 worktree
**Artifact Location:** 
- Session file: /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.swe-ommd-session (shows task=SA-206-swe-ommd, cwd=SA-206 worktree)
- SA-205 worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-205-swe-ommd/oh-my-moda
- Evidence of uncommitted changes: `git status --porcelain` shows M crates/oh-my-moda-cli/src/main.rs, ?? crates/oh-my-moda-cli/src/device_code_flow.rs
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.swe-ommd-session to confirm session shows task=SA-206-swe-ommd (not SA-205)
2. Verify SA-205 worktree has uncommitted changes via `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-205-swe-ommd/oh-my-moda status --porcelain`
3. Log this defect in backlog with Source=defect
4. Assign swe-N to investigate and resolve the uncommitted changes (determine if changes should be committed to SA-205 branch or discarded)
**Notes:** This defect affects worktree hygiene and may block future batches if left uncommitted.