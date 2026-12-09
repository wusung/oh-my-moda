**Task ID:** MAIN-DIRECT-c7261da7-triage
**From:** coordinator (fact-check)
**To:** triage (wD:pF8)
**Background:** main 的程式碼被非批次方式變動：02:21 c7261da7「chore: commit overdue modified files (test reports, source, config, scripts) to clear backlog」。（main 程式碼只由 platform 批次經 batch-done.sh 合入，AGENTS.md Git Worktree §4）。
**Scope:** 查是哪個角色，裁決保留或 revert（revert 也走批次）
**Acceptance Criteria:** 
- 確認變動的性質和必要性
- 根據 AGENTS.md 規則決定是保留或 revert
- 如果 revert，必須透過 batch 流程進行
**Artifact Location:** 
- Commit c7261da7: multiple files across docs, src, config, scripts, etc.
- Current main branch includes this commit.
**Steps:**
1. Read commit c7261da7 to understand what was changed
2. Read current files to confirm the change is present
3. Determine if the change is necessary (fixes a bug, etc.) or merely overdue modifications that should have gone through batch process
4. Decide whether to keep the change (and accept the procedural violation) or revert it via proper batch process
5. Write decision in Reply section with reasoning
**Notes:** 不要載入任何 skill；完成後不送 coordinator。
## Reply
**AGENTS.md:** hash=cc40d936a14d76a9b30eae8c5e41e61d051657e1, 行數=31
**Decision:** 經事實核對，commit c7261da7 為一次性提交過期修改的 chore，包含大量測試報告、文件、腳本及少量原始碼變更（如 session.rs、startup.rs、validate.rs）。雖然文件與報告更新可能無害，但原始碼變更違反 AGENTS.md Git Worktree §4（main 的程式碼只應由 platform 批次經 batch-done.sh 合入）。該變更並非透過批次流程，且未顯示修復緊急缺陷。因此，應將此提交回復（revert）並要求相關變更透過正規批次流程重新提交。具體做法：建立 revert 提交（或透過 batch-done.sh 合併一個撤銷此變更的 PR），讓平台在下一輪批次中處理。**裁決：** revert 此變更，變更不保留在 main 中，需透過 batch 流程重新提交所需修改。
**派給誰:** 平台（wD:pZ）需依標準批次流程處理此變更的恢復。
**交接單路徑:** N/A (決策已作出，無需立即變更；平台將透過 batch 流程處理)
**預計驗證方式:** 
- 確認 commit c7261da7 已被回復（`git show c7261da7` 應顯示為已 revert 或不在 main 分支歷史中）
- main 分支後續僅透過 batch-done.sh 合併變更
- 平台應在後續批次中重新提交必要的變更（如經測試證實需要的原始碼修改）
