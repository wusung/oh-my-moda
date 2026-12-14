**Task ID:** SA-205-swe-ommd-wrong-task-execution-repair
**From:** lead (wD:pT)
**To:** swe-N
**Assignee:** <specific swe-N to be assigned>
**Background:** The user requested monitoring of SA-060 task (as per OMMD-WATCH log), but swe-ommd agent is currently executing SA-205 task (device code flow authentication). This indicates a mismatch between user request and agent execution, possibly due to worktree switching failure or session/task tracking issues.
**Scope:** Fix the ommd agent's task execution mechanism to ensure it properly executes the task requested via monitoring system or dispatch instructions, rather than persisting with a specific task mode.
**Acceptance Criteria:** 
- When user requests monitoring of task X via monitoring system, ommd executes task X
- Agent does not persistently execute a specific task (like SA-205 with device code flow) when monitoring system requests different tasks
- Task execution aligns with monitoring system requests and dispatch instructions
- No more wrong task executions observed in OMMD-WATCH monitoring
**Artifact Location:** 
- ommd source code: /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/src/task_executor.rs
- ommd source code: /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/src/persistent_mode_manager.rs
- ommd source code: /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/src/monitoring_listener.rs
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/src/task_executor.rs to understand how ommd selects and executes tasks
2. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/src/persistent_mode_manager.rs to understand how persistent execution modes (like device code flow) are managed
3. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/src/monitoring_listener.rs to understand how ommd receives monitoring system requests
4. Identify why persistent execution modes override monitoring system task requests
5. Fix the task execution mechanism to ensure:
   - Monitoring system requests take precedence over persistent execution modes
   - Persistent modes are only used when explicitly requested and appropriate for the current task
   - Task switching properly resets persistent modes when switching to tasks that don't require them
6. Ensure that when switching tasks, any persistent execution mode state is properly cleared or reconfigured for the new task
7. Test by requesting ommd to execute various tasks while testing persistence of execution modes
8. Verify fix by checking that OMMD-WATCH no longer reports wrong task executions
9. Report findings back to lead via herdr agent prompt