**Task ID:** USAGE-acceptedits
**From:** pm（wD:pW）
**To:** platform
**Assignee:** platform
**日期：** 2026-12-22
**Background:** PM 核准加註（來源：/home/ubuntu/Workspace/oh-my-moda/handoff/USAGE-sandbox-platform.md 的「未處理」第 2 點）。`acceptEdits` 可能未經核准就執行命令、寫入工作目錄以外的檔案或刪除檔案（D-134、D-135、D-140；PM 實測 v0.8.0-rc.16、v0.9.0-rc.5、v0.10.0-rc.1），修正尚未進入任何已部署版本。使用說明仍把它當成一般選項與範例。

**Scope:** 只改 `/home/ubuntu/Workspace/oh-my-moda/docs/usage.md` 與 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/usage.md`。只寫影響與建議，不寫觸發方式。段落標題與「（對應 …）」保留。

**Steps:**
1. **D-066 一節放完整警告**，置於節首：
   > **注意：目前任何專案都不建議使用 `acceptEdits`（含別名 `accept`）。** 它可能未經核准就執行命令、寫入工作目錄以外的檔案或刪除檔案（D-134、D-135、D-140）。請改用 `default` 模式逐次核准。
   - 同節「用 `../` 跳出工作目錄，或經由 symlink 指向外部的路徑，都視為範圍外」不完全正確：改為註明部分經由 symlink 的寫入目前仍會放行（D-134）。
   - 同節的 JSON 範例保留，用來說明 `additionalDirectories`；上方須有警告。
2. **D-058 一節：** 對照表保留 `acceptEdits`。JSON 範例改用 `"defaultMode": "plan"`。表格下加一行：不建議使用 `acceptEdits` 與 `accept`，見 D-066 一節。
3. **D-057 一節：** 刪除 `ommd -p --permission-mode acceptEdits "修正 lint 錯誤"` 這行範例，加一行同上的提醒。同一段的 `--permission-mode auto` 範例加註：只有含 D-128 修正的版本才適合使用，見 D-128 一節。
4. **SA-203 一節與 `oh-my-moda/docs/usage.md` 的計畫核准選單：** `accept-auto` 會切到 `acceptEdits`，加註不建議選用，請改選 `accept-manual`。
5. 以 `rg -n -i 'acceptEdits|accept-auto' <兩個檔案的絕對路徑>` 逐一檢查，沒有任何一處把它當成建議做法。

**Acceptance Criteria:** 步驟 1～4 都已寫入；步驟 5 的輸出貼在 Reply；附 `git log -1 --stat` 真實輸出，commit 只含這兩個檔案與本單。
**移除時點:** D-134、D-135、D-140 都進入同一版並驗收 PASS 後，PM 另行通知改寫為版本說明。在那之前不要移除。
**優先度:** 一般，不擋出版。

## Reply
