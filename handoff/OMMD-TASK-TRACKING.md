**Task ID:** OMMD-TASK-TRACKING
**From:** triage (wD:pF8)
**To:** PM (wD:pW)
**Assignee:** PM
**Background:** ommd 任務追蹤不一致：session 中記錄的任務與實際工作的任務不符，導致 ommd-watch 監控顯示錯誤的任務資訊。例如，ommd 宣稱處理 SA-204 但實際處理 SA-208（見 docs/bootstrap/ommd-watch.md 09:07:00、09:07:37 等）。經事實核對，根因是 ommd 在啟動時未將 --name 參數傳遞給 CLI，導致 session.name 保持為 None 或預設值（見 swe-ommd-start.sh 和 swe-ommd-reload.sh 中的 ommd 呼叫缺少 --name 參數）。
**Scope:** 請 PM 登錄缺陷（source=defect），描述 ommd 任務追蹤不一致問題，以便 lead 後續派 swe-N 修改。
**Acceptance Criteria:**
1. PM 已在 backlog（oh-my-moda/docs/requirements/backlog.md）中登錄缺陷，source=defect。
2. 缺陷描述包含：ommd 在啟動時未傳遞 --name 參數導致 session.name 不正確，造成任務追蹤不一致。
3. 缺陷 ID 明確（例如 DEF-XXX）。
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/handoff/OMMD-TASK-TRACKING.md
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/bootstrap/ommd-watch.md 以確認 ommd 任務追蹤不一致的證據（例如 09:07:00、09:07:37、09:13:00、09:21:00、09:23:00、09:27:00、09:29:00 等時間戳）。
2. Edit /home/ubuntu/Workspace/oh-my-moda/docs/requirements/backlog.md：在適當位置加入一條缺陷記錄，source=defect，描述如下：
   - Task ID: OMMD-TASK-TRACKING
   - Source: defect
   - Description: ommd 在啟動時未傳遞 --name 參數給 CLI，導致 session.name 保持為 None 或預設值，造成任務追蹤不一致（session 顯示的任務與實際工作的任務不符）。修正方法是在 swe-ommd-start.sh 和 swe-ommd-reload.sh 中加入 --name <task_id> 參數。
3. Commit 變更：git add docs/requirements/backlog.md && git commit -m "PM 登錄缺陷: OMMD-TASK-TRACKING (source=defect)"
**Notes:** 此缺陷導致 ommd-watch 監控顯示錯誤的任務資訊，影響除錯和監控的準確性. 經事實核對，swe-ommd-start.sh 和 swe-ommd-reload.sh 中的 ommd 呼叫缺少 --name 參數，是導致 session.name 未正確設定的直接原因。
## Reply
**AGENTS.md:** hash=95e5ca9, 行數=418
**Decision:** ommd 任務追蹤不一致確實存在，根因是 ommd 在啟動時未將 --name 參數傳遞給 CLI，導致 session.name 保持為 None 或預設值。經事實核對，swe-ommd-start.sh 和 swe-ommd-reload.sh 中的 ommd 呼叫缺少 --name 參數，而 session 系統依賴此參數來設定顯示名稱。修正方法是在這兩個腳本中加入 --name <task_id> 參數，其中 task_id 來自工作樹名稱或 .swe-ommd-session 檔案。
**派給誰:** PM（請登錄缺陷後，lead 將派 swe-N 修改）
**交接單路徑:** /home/ubuntu/Workspace/oh-my-moda/handoff/OMMD-TASK-TRACKING-swe-N.md (由 PM 登錄缺陷後，lead 建立派給 swe-N)
**預計驗證方式:** PM 登錄缺陷後，lead 派 swe-N 修改，重新啟動 swe-ommd 後，ommd-watch 監控顯示的 session task 與實際工作的任務 ID 一致。