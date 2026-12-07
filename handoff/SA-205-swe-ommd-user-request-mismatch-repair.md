**Task ID:** SA-205-swe-ommd-user-request-mismatch-repair
**From:** lead (wD:pT)
**To:** swe-N
**Assignee:** <specific swe-N to be assigned>
**Background:** The user requested monitoring of SA-204 task (as per OMMD-WATCH log at 2026-12-07 22:57:00), but swe-ommd agent is currently executing SA-205 task (device code flow authentication). This indicates a mismatch between user request via monitoring system and actual agent execution.
**Scope:** Fix the ommd agent's monitoring system integration to properly respond to user task requests sent via the monitoring system, ensuring the agent switches to the requested task when monitoring system instructions are received.
**Acceptance Criteria:** 
- When monitoring system requests a task switch to task X, ommd switches to task X
- User requests via monitoring system are processed in a timely manner
- No more mismatches between user-requested monitoring tasks and actual agent execution
- Monitoring system integration properly handles task switch requests regardless of current agent state
**Artifact Location:** 
- ommd source code: /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/src/monitoring_listener.rs
- ommd source code: /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/src/task_switcher.rs
- ommd source code: /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/src/herdr_integration.rs
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/src/monitoring_listener.rs to understand how ommd receives monitoring system requests
2. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/src/task_switcher.rs to understand how ommd processes task switch requests
3. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/src/herdr_integration.rs to understand how ommd integrates with Herdr monitoring system
4. Identify why monitoring system requests to switch tasks (like to SA-204) are not being processed or are being ignored
5. Fix the monitoring system integration to properly handle incoming task switch requests
6. Ensure task switch requests result in:
   - Proper worktree switching via git worktree commands
   - Session file updates with new task information
   - Process restart or reconfiguration with new task parameters
7. Test by sending monitoring system requests to switch to various tasks and verifying ommd responds correctly
8. Verify fix by checking that OMMD-WATCH no longer reports mismatches between user-requested tasks and actual execution
9. Report findings back to lead via herdr agent prompt