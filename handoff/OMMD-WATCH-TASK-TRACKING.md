**Task ID:** OMMD-WATCH-TASK-TRACKING
**From:** lead (wD:pT)
**To:** PM (wD:pW)
**Assignee:** PM
**Background:** ommd-watch 監控顯示的任務資訊與實際工作不符，例如終端顯示處理 SA-204 但實際執行 SA-212 任務，而 .swe-ommd-session task 欄位顯示 SA-212。此問題源於 $COORD/.swe-ommd-session 檔案被所有 swe-ommd 共用，每次切換任務時會被覆寫，導致 watch 讀取到錯誤的 task。
**Scope:** 請 PM 登錄缺陷（source=defect），描述 ommd-watch 因 session 檔案共用導致任務追蹤不一致，以便後續改進監控機制。
**Acceptance Criteria:**
1. PM 已在 backlog（oh-my-moda/docs/requirements/backlog.md）中登錄缺陷，source=defect。
2. 缺陷描述包含：ommd-watch 讀取共用的 .swe-ommd-session 檔案，導致顯示的 task 與實際工作不符。
3. 缺陷 ID 明確（例如 DEF-XXX）。
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/handoff/OMMD-WATCH-TASK-TRACKING.md
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/bootstrap/ommd-watch.md 以確認 ommd-watch 任務追蹤不一致的證據（例如 09:40:54 條目）。
2. Edit /home/ubuntu/Workspace/oh-my-moda/docs/requirements/backlog.md：在適當位置加入一條缺陷記錄，source=defect，描述如下：
   - Task ID: OMMD-WATCH-TASK-TRACKING
   - Source: defect
   - Description: ommd-watch 讀取共用的 .swe-ommd-session 檔案，導致顯示的 task 與實際工作不符（例如終端顯示處理 SA-204 但實際執行 SA-212）。修正建議：使 session 檔案按工作樹隔離，或由 watch 直接讀取 ommd process 的 --name 參數。
3. Commit 變更：git add docs/requirements/backlog.md && git commit -m "PM 登錄缺陷: OMMD-WATCH-TASK-TRACKING (source=defect)"
**Notes:** 此缺陷導致 ommd-watch 監控顯示錯誤的任務資訊，影響除錯和監控的準確性。