**Task ID:** SA-206-swe-ommd-task-mismatch-defect
**PR:** #91 https://github.com/wusung/oh-my-moda/pull/91
**分支：** SA-206-swe-ommd-task-mismatch-defect-swe-20261277
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-206-swe-ommd-task-mismatch-defect-swe-20261277
**Head：** fe7a9c8eb3796c32fd1f37f0fa46b573cb947b3e
**標題：** SA-206-swe-ommd-task-mismatch-defect: 修復 swe-ommd session task 與 cwd 不匹配
**開立：** task_pr.py 2026-12-13 06:21:27（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-206-swe-ommd-task-mismatch-defect
**Branch:** SA-206-swe-ommd-task-mismatch-defect-swe-20261277
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-206-swe-ommd-task-mismatch-defect-swe-20261277
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-206-swe-ommd-task-mismatch-defect-swe-20261277.md

**git log --oneline main..HEAD:**
fe7a9c8e SA-206-swe-ommd-task-mismatch-defect: 修復 swe-ommd session task 與 cwd 不匹配缺陷

**改了哪些檔與原因：**
- scripts/swe-ommd-start.sh：session 寫入時的 `task=` 從 `basename($WT)` 改為從 `cwd` 所在 worktree 根目錄推導（`basename("${cwd%/oh-my-moda}")`），並用同一 `task` 變數寫入 session 與 `--name`，確保 session task 與 cwd/worktree 的 Task ID 一致，不會因 `cwd=$WT/oh-my-moda` 子目錄而變成 `task=oh-my-moda`。
- scripts/swe-ommd-reload.sh：session 缺少 `task=` 時的 fallback，由 `basename("$C")` 改為 `basename("${C%/oh-my-moda}")`，避免換版重啟時 task 與 worktree 不符。

**驗收條件：** session 檔 `.swe-ommd-session` 的 `task=` 永遠對應 `cwd` 所在 worktree 的 Task ID；`bash -n` 語法通過；本機未編譯（build／test 由 GitHub Actions 判定）。

純程式碼任務，不寫測試報告／QA，不合併、不移除 worktree。
