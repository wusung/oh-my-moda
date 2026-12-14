**Task ID:** SA-206-swe-ommd-task-mismatch-defect
**PR:** #92 https://github.com/wusung/oh-my-moda/pull/92
**分支：** SA-206-swe-ommd-task-mismatch-defect-swe-20261277
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-206-swe-ommd-task-mismatch-defect-swe-20261277
**Head：** a87708c42fee5495cdac8d52cb78cdafd845d1c4
**標題：** 修復 swe-ommd session task 與 cwd 不匹配缺陷（補 bash-ok 與純文件標記，重推 PR #91）
**開立：** task_pr.py 2026-12-13 06:57:51（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-206-swe-ommd-task-mismatch-defect
**Branch:** SA-206-swe-ommd-task-mismatch-defect-swe-20261277
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-206-swe-ommd-task-mismatch-defect-swe-20261277/oh-my-moda
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-206-swe-ommd-task-mismatch-defect-swe-20261279.md

**git log --oneline main..HEAD:**
a87708c4 SA-206-swe-ommd-task-mismatch-defect: 修復 swe-ommd session task 與 cwd 不匹配缺陷（scripts/swe-ommd-start.sh 第 40 行 jq 讀取 deployed.json 補 bash-ok 標記，符合 scripts.md 新增 bash 邏輯規則）

**改了哪些檔與原因：**
- scripts/swe-ommd-start.sh：session 寫入時的 `task=` 從 `basename($WT)` 改為從 `cwd` 所在 worktree 根目錄推導（`basename("${cwd%/oh-my-moda}")`），並用同一 `task` 變數寫入 session 與 `--name`，確保 session task 與 cwd/worktree 的 Task ID 一致，不會因 `cwd=$WT/oh-my-moda` 子目錄而變成 `task=oh-my-moda`；第 40 行 `jq` 讀取 deployed.json 部署 hash 補 `# bash-ok:` 標記（scripts.md「新腳本預設 Python」：新增 bash 邏輯的 `jq` 行以行尾標記允許，與 scripts/release-status.sh 第 12 行等既有慣例一致，避免 merge-guard bash_lint FAIL）。
- scripts/swe-ommd-reload.sh：session 缺少 `task=` 時的 fallback，由 `basename("$C")` 改為 `basename("${C%/oh-my-moda}")`，避免換版重啟時 task 與 worktree 不符。

**驗收條件：** session 檔 `.swe-ommd-session` 的 `task=` 永遠對應 `cwd` 所在 worktree 的 Task ID；`bash -n` 語法通過；bash_lint 通過；本機未編譯（build／test 由 GitHub Actions 判定）。

**純文件：** 是

不寫測試報告／QA，不合併、不移除 worktree。

**已合入：** PR #92 7fb1777096ef959ad2703b6704535b9b85dcad0d（pr_merge.py）

## 封存（lead，2026-12-13）
合併單已過期：PR #92 已合併至 main（commit 7fb17770 IS ancestor of main，實際改動 a87708c4 IS ancestor of main）。分支 SA-206-swe-ommd-task-mismatch-defect-swe-20261277 無本地 worktree，main 上已有對應程式碼 commit，本合併單無進一步處理必要，移至 handoff/archive/ 作廢。

## Reply
**AGENTS.md:** hash=3cbf2f27603cae4259ab311e2f4ccb32238142563147b715ed016fc538237ead, 行數=45
**Decision:** MERGE-UNKNOWN 裁決：作廢。SA-206-swe-ommd-task-mismatch-defect-merge-platform.md 對應的 PR #92 已合併至 main（merge commit 7fb17770、改動 commit a87708c4 均為 main 祖先），分支 SA-206-swe-ommd-task-mismatch-defect-swe-20261277 無本地 worktree，main 上已有程式碼 commit。合併單無進一步處理必要，移至 handoff/archive/ 作廢，無需續做、無需派工。
**派給誰:** 無需派工（PR #92 已合併，合併單已封存）
**不需修:** 是（分支已合入 main，改動已過期，作廢無需修正）
**交接單路徑:** /home/ubuntu/Workspace/oh-my-moda/handoff/archive/SA-206-swe-ommd-task-mismatch-defect-merge-platform.md
**預計驗證方式:** 
- 確認 `git merge-base --is-ancestor a87708c4 main` 為 IS ancestor，
- 確認 `git merge-base --is-ancestor 7fb17770 main` 為 IS ancestor，
- 確認 `handoff/archive/SA-206-swe-ommd-task-mismatch-defect-merge-platform.md` 存在，
- 確認 `handoff/SA-206-swe-ommd-task-mismatch-defect-merge-platform.md` 不再存在，
