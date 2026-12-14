**Task ID:** SA-204-swe-ommd
**From:** triage (wD:pF8)
**To:** swe-ommd (pane wD:pDM)
**Background:** The ommd agent exhibited task switching confusion when processing handoff files for different tasks, leading to cross-worktree operations and tool failures.
**Assignee:** swe-ommd (pane wD:pDM)
**Scope:** Fix ommd's task switching mechanism to properly handle context when reading handoff files for different tasks.
**Acceptance Criteria:** 
- When reading a handoff file for task X, ommd should switch to worktree for task X
- Tool invocations should include proper path arguments
- ommd should not mix references between different task worktrees
**Artifact Location:** 
- /home/ubuntu/Workspace/oh-my-moda-wt/SA-204-swe-ommd/oh-my-moda (current worktree)
- Session file: /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.swe-ommd-session
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates/oh-my-moda-cli/src/main.rs to understand how ommd processes handoff files
2. Identify where task switching/context handling occurs in the code
3. Fix the logic to properly switch worktree context when processing handoff files for different tasks
4. Ensure Write tool invocations always include valid path arguments
5. Verify fix by executing ommd with handoff files for different tasks and checking for proper behavior
6. Bash: cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-204-swe-ommd/oh-my-moda && cargo check --workspace
7. If cargo check 通過，則 git add 自己改的檔案並 commit，訊息以 `SA-204-swe-ommd:` 開頭。
**Notes:** 試跑：做到哪算哪；只改本 worktree、cargo check、commit 到自己的分支；不寫合併單、不改 backlog／changelog、不通知 platform。僅做到個人滿意或卡住時停止，由監控者繼續觀察。