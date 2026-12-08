**Task ID:** SA-210-swe-ommd-session-task-mismatch-defect
**From:** triage (wD:pF8)
**To:** pm (wD:pW)
**Assignee:** PM
**Background:** The swe-ommd agent session file shows task=SA-206-swe-ommd and cwd points to SA-206 worktree, but the ommd pane (wD:pDM) is actually located in SA-210-swe-ommd worktree. This session/task mismatch violates the expectation that the session file should accurately reflect the current work being done by the ommd agent.
**Scope:** Log this defect in backlog with Source=defect so PM can assign swe-N to investigate and resolve the session/task tracking issue (e.g., fix ommd's session file updating mechanism when switching tasks).
**Acceptance Criteria:** 
- Defect logged in backlog with Source=defect
- PM assigns swe-N to investigate and resolve the session/task mismatch
**Artifact Location:** 
- Session file: /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.swe-ommd-session (shows task=SA-206-swe-ommd, cwd=SA-206 worktree)
- ommd pane location: wD:pDM in /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-ommd/oh-my-moda
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.swe-ommd-session to confirm session shows task=SA-206-swe-ommd
2. Verify ommd agent pane wD:pDM shows it's in SA-210-swe-ommd worktree
3. Log this defect in backlog with Source=defect
4. Assign swe-N to investigate and resolve the session/task mismatch (determine root cause and fix ommd's session tracking)
**Notes:** This defect affects task tracking and may lead to confusion about what work is actually being done. Similar issues have been seen in SA-205, SA-206, and SA-078 tasks.

## Reply
**AGENTS.md:** hash=7a2febc, 行數=458
**Decision:** 已建立此缺陷交接單並透過 herdr agent prompt 通知 PM（wD:pW）請其依照缺陷處理流程登錄 backlog（Source=defect）並指派 swe-N 調查。目前無需進一步派工，等待 PM 行動。
**派給誰:** 無需派工（已通知 PM）
**交接單路徑:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-210-swe-ommd-session-task-mismatch-defect.md
**預計驗證方式:** PM 將在 backlog 中加入 Source=defect 的條目並指派 swe-N 後，swe-N 將透過 handoff 調查並處理會話/task 不匹配問題。