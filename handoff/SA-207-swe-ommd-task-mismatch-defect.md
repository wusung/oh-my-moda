**Task ID:** SA-207-swe-ommd-task-mismatch-defect
**From:** triage (wD:pF8)
**To:** pm (wD:pW)
**Assignee:** PM
**Background:** The swe-ommd agent session file shows task=SA-207-swe-ommd and cwd points to SA-207 worktree, but the user reported via OMMD-WATCH that the requested task was SA-060 or SA-204 (task mismatch). This violates the expectation that the swe-ommd agent should work on the assigned task. The agent may be confused or the task dispatch mechanism may have failed.
**Scope:** Log this defect in backlog with Source=defect so PM can assign swe-N to investigate and resolve the task mismatch (e.g., clarify task, reassign, or fix ommd's task tracking).
**Acceptance Criteria:** 
- Defect logged in backlog with Source=defect
- PM assigns swe-N to investigate and resolve the task mismatch
**Artifact Location:** 
- Session file: /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.swe-ommd-session (shows task=SA-207-swe-ommd)
- Evidence of user request: OMMD-WATCH message indicating requested SA-060 or SA-204
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.swe-ommd-session to confirm session shows task=SA-207-swe-ommd
2. Verify OMMD-WATCH message or handoff records indicating requested task was SA-060 or SA-204
3. Log this defect in backlog with Source=defect
4. Assign swe-N to investigate and resolve the task mismatch (determine correct task and ensure ommd agent works on it)
**Notes:** This defect affects task tracking and may lead to work being done on wrong tasks.

## Reply
**AGENTS.md:** hash=b88446e, 行數=448
**Decision:** 已登錄此 defect 至 handoff/ 並透過 herdr agent prompt 通知 PM（wD:pW）請其依照缺陷處理流程登錄 backlog（Source=defect）並指派 swe-N 調查。目前無需進一步派工，等待 PM 行動。
**派給誰:** 無需派工（已通知 PM）
**交接單路徑:** N/A (已建立本 handoff 檔案並通知 PM)
**預計驗證方式:** PM 將在 backlog 中加入 Source=defect 的條目並指派 swe-N 後，swe-N 將透過 handoff 調查並處理任務不匹配問題。