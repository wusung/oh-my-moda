**Task ID:** SA-205-swe-ommd-device-code-flow-mismatch-repair
**From:** lead (wD:pT)
**To:** swe-N
**Assignee:** <specific swe-N to be assigned>
**Background:** The user requested monitoring of SA-060 task (as per OMMD-WATCH log at 2026-12-07 22:59:00), but swe-ommd agent is executing SA-205 task with device code flow authentication (--device-code-flow option). This indicates the agent is not responding to the monitoring system's request to switch tasks and is instead continuing with a specific execution mode.
**Scope:** Fix the ommd agent's task switching mechanism to properly respond to monitoring system requests to change tasks, rather than ignoring them in favor of existing command line arguments or execution modes.
**Acceptance Criteria:** 
- When monitoring system requests a task switch to task X, ommd switches to task X regardless of current execution mode
- Command line arguments like --device-code-flow do not prevent task switching via monitoring system
- Monitoring system requests take precedence over persistent execution modes
- No more mismatches between user-requested monitoring tasks and actual agent execution observed in OMMD-WATCH
**Artifact Location:** 
- ommd source code: /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/src/monitoring_listener.rs
- ommd source code: /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/src/task_switcher.rs
- ommd source code: /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/src/argument_parser.rs
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/src/monitoring_listener.rs to understand how ommd receives monitoring system requests
2. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/src/task_switcher.rs to understand how ommd processes task switch requests
3. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/src/argument_parser.rs to understand how command line arguments are processed
4. Identify why monitoring system requests to switch tasks are being ignored when certain execution modes (like device code flow) are active
5. Fix the task switching mechanism to ensure monitoring system requests take precedence over persistent execution modes
6. Ensure that when a task switch request is received, ommd properly:
   - Switches to the requested worktree
   - Updates the session file with new task information
   - Resets execution mode as appropriate for the new task
7. Test by sending monitoring system requests to switch tasks while ommd is running with various command line arguments
8. Verify fix by checking that OMMD-WATCH no longer reports mismatches between user-requested tasks and actual execution
9. Report findings back to lead via herdr agent prompt