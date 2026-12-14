**Task ID:** SA-078-swe-ommd-fix-session-task-mismatch
**From:** triage (wD:pF8)
**To:** swe-ommd (pane wD:pDM)
**Assignee:** swe-ommd (pane wD:pDM)
**Background:** The ommd agent exhibited a session/task mismatch where the session file showed task=SA-078-swe-ommd but the agent was actually processing SA-205 task (reading SA-205 related files, modifying main.rs). This occurred after SA-078-swe-ommd became idle and SA-205-swe-ommd was dispatched as a new try-out task.
**Scope:** Fix ommd's session/task tracking mechanism to properly update the session file when switching between tasks.
**Acceptance Criteria:** 
- When ommd switches to work on a different task, the session file is updated to reflect the new task
- No cross-worktree operations occur due to stale session/task information
- ommd properly handles task transitions when dispatched via idle processing
**Artifact Location:** 
- /home/ubuntu/Workspace/oh-my-moda-wt/SA-078-swe-ommd/oh-my-moda (current worktree)
- Session file: /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.swe-ommd-session
- SA-205 worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-205-swe-ommd/oh-my-moda
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates/oh-my-moda-cli/src/main.rs to understand how ommd handles task switching and session updates
2. Identify where task switching/context handling occurs in the code (particularly around idle task dispatch)
3. Fix the logic to properly update the session file when switching to a new task
4. Ensure session file updates happen before any tool operations in the new task context
5. Verify fix by checking that when ommd switches tasks, the session file matches the actual work being done
6. Bash: cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-078-swe-ommd/oh-my-moda && cargo check --workspace
7. If cargo check 通過，則 git add 自己改的檔案並 commit，訊息以 `SA-078-swe-ommd-fix-session-task-mismatch:` 開頭。
**Notes:** 試跑：做到哪算哪；只改本 worktree、cargo check、commit 到自己的分支；不寫合併單、不改 backlog／changelog、不通知 platform。僅做到個人滿意或卡住時停止，由監控者繼續觀察。