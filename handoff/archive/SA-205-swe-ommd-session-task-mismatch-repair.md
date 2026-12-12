**Task ID:** SA-205-swe-ommd-session-task-mismatch-repair
**From:** lead (wD:pT)
**To:** swe-N
**Assignee:** <specific swe-N to be assigned>
**Background:** The swe-ommd agent session file shows task=SA-205-swe-ommd and cwd points to SA-205 worktree, but the ommd pane (wD:pDM) is actually located in SA-060-swe-ommd worktree. Additionally, the ommd process is running with --name SA-060-swe-ommd parameter, indicating the agent is actually executing SA-060 task (ultrareview). This session/task mismatch violates the expectation that the session file should accurately reflect the current work being done by the ommd agent.
**Scope:** Fix the ommd agent's session tracking mechanism and command line argument handling to ensure session file accurately reflects the actual worktree and task being executed.
**Acceptance Criteria:** 
- Session file task field matches the actual task being executed by ommd process
- Session file cwd matches the actual worktree where ommd is running
- Command line arguments (like --name, --device-code-flow) properly update session metadata when processed
- No more session/task mismatches observed in OMMD-WATCH monitoring
**Artifact Location:** 
- ommd source code: /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/src/session_tracker.rs
- ommd source code: /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/src/argument_parser.rs
- Session file: /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.swe-ommd-session
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/src/session_tracker.rs to understand how session file is updated
2. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/src/argument_parser.rs to understand how command line arguments are processed
3. Identify why session file is not updated when ommd processes command line arguments like --name or switches worktrees
4. Fix session tracking to update session file immediately when:
   - Worktree is switched (cwd changes)
   - Task name changes (via --name parameter)
   - Execution mode changes (via --device-code-flow or other flags)
5. Ensure session file updates happen atomically and before any task execution begins
6. Test by launching ommd with various command line arguments and verifying session file updates correctly
7. Verify fix by checking that OMMD-WATCH no longer reports session/task mismatches
8. Report findings back to lead via herdr agent prompt