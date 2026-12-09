**Task ID:** SA-205-swe-ommd-worktree-switch-failure-repair
**From:** lead (wD:pT)
**To:** swe-N
**Assignee:** <specific swe-N to be assigned>
**Background:** The swe-ommd agent session file indicates task=SA-205-swe-ommd with cwd pointing to SA-205 worktree, but the ommd pane (wD:pDM) is actually located in SA-060-swe-ommd worktree. This indicates the agent failed to switch to the intended SA-205 worktree when dispatched, violating worktree isolation requirements and causing session/task mismatch.
**Scope:** Fix the ommd agent's worktree switching mechanism to ensure it properly switches to the dispatched worktree when processing handoff instructions.
**Acceptance Criteria:** 
- When ommd receives a handoff instruction for task X, it switches to the correct worktree for task X
- Session file accurately reflects the current worktree and task being executed
- No more session/task mismatches observed in OMMD-WATCH monitoring
**Artifact Location:** 
- ommd source code: /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/src/ (task switching logic)
- Session file: /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.swe-ommd-session
- Worktree paths: /home/ubuntu/Workspace/oh-my-moda-wt/*/oh-my-moda/
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/src/agent_dispatch.rs to understand how ommd processes handoff instructions
2. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/src/worktree_manager.rs to understand worktree switching logic
3. Identify why worktree switching fails when processing handoff instructions (possibly race condition or incorrect path resolution)
4. Fix the worktree switching mechanism to properly change cwd and update session file when switching tasks
5. Ensure session file is updated immediately after worktree switch, before any task execution begins
6. Test by dispatching ommd to different worktrees and verifying session/file consistency
7. Verify fix by checking that OMMD-WATCH no longer reports session/task mismatches
8. Report findings back to lead via herdr agent prompt