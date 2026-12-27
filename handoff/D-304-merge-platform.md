**Task ID:** D-304
**PR:** #896 https://github.com/wusung/oh-my-moda/pull/896
**分支：** D-304-swe-20262524
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/independent-dev-20261227
**Head：** 629fbffe077627cd0eb2989080ac3c63501ff235
**標題：** D-304: ommd-sandbox 保留上限（sandbox_gc 回歸沙盒自動刪）
**開立：** task_pr.py 2026-12-27 20:39:14（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-304
**PR:** #896 https://github.com/wusung/oh-my-moda/pull/896
**分支：** D-304-swe-20262524
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/independent-dev-20261227
**Head：** 629fbffe077627cd0eb2989080ac3c63501ff235
**標題：** D-304: ommd-sandbox 保留上限（sandbox_gc 回歸沙盒自動刪）
**開立：** task_pr.py 2026-12-27 17:03:03（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-304：ommd-sandbox 保留上限（sandbox_gc 回歸沙盒自動刪）

Task ID: D-304
分支：D-304-swe-20262524
worktree：/home/ubuntu/Workspace/oh-my-moda-wt/independent-dev-20261227/oh-my-moda
派工單：handoff/independent-dev-20261227-swe-20262524.md

改了哪些檔與原因：
- scripts/py/sandbox_gc.py：新增 YYYYMMDD-HHMMSS 沙盒份數上限（SANDBOX_KEEP_MAX=3），超過 3 份的時間戳記沙盒保留時數縮為 SANDBOX_CAP_IDLE_H（預設 2）小時，不看磁碟用量；新增 --stamps-only 旗標讓 boot-sandbox.sh 建立新沙盒前清理；ignored regress-pin ommd 行程不再封鎖全部沙盒刪除。
- scripts/py/proc_guard.py：Unknown 行程新增 argv0 欄位，供 sandbox_gc 識別 regress-pin ommd。
- scripts/boot-sandbox.sh：clean() 改為呼叫 sandbox_gc.py --stamps-only --apply，移除舊 KEEP_H/TGT_H/KEEP_N bash 邏輯。
- scripts/tests/test_sandbox_gc.py：新增 cap test 與 regress-pin test。

驗收條件：
- 保留最近 3 份時間戳記沙盒，其餘自動刪除（D-304）
- 在產生目錄的流程（boot-sandbox.sh）加保留上限，防止再次累積
- 先 du -sh 與 ls -lt 記錄現況；動刪前先列出將刪除的目錄清單，不誤刪正在跑的目錄

純文件：否
**純設定：** 是
大量刪除：否

git log --oneline main..HEAD：
629fbffe0 D-304: ommd-sandbox 保留上限（sandbox_gc 回歸沙盒自動刪）

Co-Authored-By: Claude Code <noreply@anthropic.com>

**已合入：** PR #896 cc602ad51dde510df809de54e7b8777058f299f1（pr_merge.py）
