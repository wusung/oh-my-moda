**Task ID:** D-447-handoff-gap
**PR:** #1241 https://github.com/wusung/oh-my-moda/pull/1241
**分支：** D-447-handoff-gap-swe-20263084
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-447-handoff-gap-swe-20263084
**Head：** 2a2f76e33a8e614bb8693b13b82f4c376b8dbca8
**標題：** D-447-handoff-gap: 合併檢查名額與合併觸發
**開立：** task_pr.py 2027-01-02 15:19:45（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**純設定：** 是
（crates/ 無改動）

測試輸出摘要：
- scripts/tests/test_merge_check.py 新增 3 個 D-447-handoff-gap 測試（passed_at 名額期限、release_slot 立即釋放），24/24 通過（既有 21 + 新增 3）。
- scripts/tests/test_task_merge.py：58/58 通過。
- 全套 1688 測試，10 個既失敗皆為沙盒環境條件（test_pr_gc/test_tmp_gc/test_wt_target_gc/test_pr_lib），與本改動無關，非迴歸。

修法：
1. merge_check.py：pass 紀錄寫 passed_at，名額期限由通過時點起算（不再以最後觸發時的 at），避免名額在推進器下一輪推 platform 前過期；新增 release_slot() 於 conflict、暫緩合併、user-merge 時立即釋放名額，不等 HOLD。
2. pr_merge.py：衝突、暫緩合併、等使用者合併時呼叫 release_slot 立即釋放名額（修法 3）。
3. handoff/ 回到 merge-base 版本（不攜帶交接單變動，不觸發 merge-guard）。

沿用 PR 紀錄 handoff/D-447-handoff-gap-merge-platform.md 的標題與說明。

Lead 審查：head `2a2f76e33a` 部分修正可先合入，解除暫緩（2027-01-02）。未做的三項見派工單最後一節。

**已合入：** PR #1241 04d79a0fa10a31ddc1f595004e8375cda6dc787c（pr_merge.py）
