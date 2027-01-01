**Task ID:** D-447
**PR:** #1207 https://github.com/wusung/oh-my-moda/pull/1207
**分支：** D-447-swe-20262898
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-447-swe-20262898
**Head：** 31272716fe7785c55904775280249f0db039e9d9
**標題：** 合併編譯檢查通過後名額保留到併入
**開立：** task_pr.py 2027-01-01 13:04:14（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**純設定：** 是
（crates/ 無改動）

測試輸出摘要：
- scripts/tests/test_merge_check.py 新增 7 個 D-447 測試（pass holder 阻塞／併入後釋放／fail 不持有／超過 HOLD／不可沿用／紀錄移除／--status 唯讀），全過。
- 既有 14 測試全部通過。

問題：合併結果編譯檢查通過後，_holder 只把 result=pending 視為持有，pass 但因其他閘門（review FAIL、衝突、CI 失敗、user-merge、暫緩合併、PR 已關閉）合不了的 PR 長期佔名額 30 分鐘，卡住整條 Rust PR 佇列。

修法：pass 但結果仍可沿用、未超過 HOLD 且 head 尚未併入 main 時繼續持有名額；pass 但已併入 main、過期、不可沿用、非 pass 或紀錄被移除（PR 已關閉）→ 立即釋放，其他 Rust PR 立即取得，不等 HOLD。

規則已同步進 scripts.md 與 lifecycle.md 第 5a 步。

**已合入：** PR #1207 cd590c5d7ff83b52255740bd56a48239fd84b8bc（pr_merge.py）
