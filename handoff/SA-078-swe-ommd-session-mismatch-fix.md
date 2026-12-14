**Task ID:** SA-078-swe-ommd-session-mismatch-fix
**From:** pm (wD:pW)
**To:** swe-N
**Assignee:** swe-N (to be assigned by lead)
**Background:** The ommd agent is exhibiting a session/task mismatch where the session file indicates one task but the agent is actually working on a different task. This leads to cross-worktree operations and potential data corruption. Specifically, session file shows task=SA-078-swe-ommd but agent is working in SA-205-swe-ommd worktree.
**Scope:** Investigate and fix the ommd session/task tracking mechanism to ensure that when ommd switches tasks or starts working on a new handoff, it properly updates the session file to reflect the current task.
**Acceptance Criteria:** 
- Session file correctly reflects the task that ommd is actually working on
- No more cross-worktree operations where session and actual worktree mismatch
- ommd properly updates session/task tracking when switching between tasks
**Artifact Location:** 
- ommd session management code: oh-my-moda/crates/oh-my-moda-agent/src/session.rs
- Session file: /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.swe-ommd-session
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates/oh-my-moda-agent/src/session.rs to understand current session tracking implementation
2. Investigate where and how the session/task mismatch occurs (look for places where task or cwd is not properly updated when switching work)
3. Fix the session tracking mechanism to ensure proper updates when tasks change
4. Test the fix by switching between different handoff files and verifying session file matches actual work
5. Run `cargo check --workspace` to ensure no compilation errors
6. Commit changes to your swe-N worktree branch
7. Write handoff/merge-platform.md with:
   - Task ID: SA-078-swe-ommd-session-mismatch-fix
   - Branch name: <your-branch-name>
   - Worktree path: <your-worktree-path>
   - Original handoff: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-078-swe-ommd-session-mismatch-fix.md
   - cargo check last 5 lines of output
   - git log showing your commits
   - List of changed files and reasons
   - Acceptance criteria from this handoff
**Notes:**
- This fix addresses the session/task mismatch defect logged as D-027 in the backlog
- Focus on the session store update logic when tasks are switched
- Ensure that when ommd starts processing a handoff for task X, the session file correctly shows task=X
- Follow AGENTS.md §4.1 for proper tool usage in your implementation