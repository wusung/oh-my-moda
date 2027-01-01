**Task ID:** D-397
**PR:** #1214 https://github.com/wusung/oh-my-moda/pull/1214
**分支：** D-397-swe-20262906
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-397-swe-20262906
**Head：** aea0ec1ff38df4aacd29710dae3c84bb77f6aff0
**標題：** D-397: 修正 attach/respawn 權限模式寫回競態並移除診斷輸出
**開立：** task_pr.py 2027-01-02 02:39:51（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID：D-397
分支：D-397-swe-20262906
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/D-397-swe-20262906
交接單路徑：/home/ubuntu/Workspace/oh-my-moda/handoff/D-397-swe-20263015.md

git log --oneline main..HEAD：
aea0ec1ff3 D-397: apply_mode_with_notice Absent 分支不強制 Manual，保留 settings defaultMode，避免覆寫背景工作階段 bypassPermissions 導致 d248 l4/l5 工具呼叫被拒
733d6584dc D-397: 將 attach 的 follow_log 改回與 main 一致（同步顯示日誌再檢查 conversation），修 d181/d248 l4 附會日誌顯示與會話狀態失敗
d3ce596850 D-397: 移除 interactive_loop /tmp/d397_debug_interactive.log 除錯輸出殘留
d10a267d70 D-397: 修正 attach/respawn 權限模式寫回競態並移除診斷輸出
c596b9d76a D-397: 將 permission_mode 寫回移回 interactive_loop READO 前，壓縮符合 module baseline
c0fa39f0b9 D-397: 將 permission_mode 寫回移回 interactive_loop READO 前，修 d397 壞值回退測試
2cc44ae61b D-397: 加入除錯輸出診斷 unrecognised 寫回路徑，暫時
f1022b0664 D-397: 靜默回退 Unrecognised 模式，移除 eprintln 避免干擾 attach pty 時序
df6e93aa41 D-397: 移除臨時除錯輸出，回到僅 unrecognised 測試失敗
ab13f19fc1 D-397: 臨時除錯輸出（診斷 unrecognised 寫回路徑），未移除
2384196274 D-397: 恢復 attach_background_permission_mode_recorder 立即寫回，補 Absent 預設 manual
377fbc0e0c D-397: 將 permission_mode 寫回前移至 READO 前，修 d397 壞值回退測試失敗
7f76b5664d D-397: 移除 interactive_loop 重複寫回，修 module_lint 超標
3fefa62c15 Merge branch 'main' into D-397-swe-20262906
1a19e5328a D-397: 解決與 main 的合併衝突
745512f0d3 D-397: 移除偵錯輸出，d397_ 邏輯已就緒
b34122c13f D-397: 附加偵錯輸出以取得 attach 子行程讀取紀錄的證據
6543631841 D-397: 移除偵錯輸出，d397_ 全過
487cf5d866 D-397: 回歸 Absent 為 mode 原樣傳遞，補 defaultMode 保留測試
2b61d82e49 D-397: 紀錄的權限模式覆蓋啟動旗標，壞值回退 Manual
51c773228f D-397: attach/respawn 讀取並套用紀錄的權限模式
a0c52b04d0 D-397: 背景工作階段紀錄欄位與權限模式寫入

本次修正與原因：
- review agent FAIL（head d10a267d70）：interactive.rs:60-63 每次進入互動模式就建立 /tmp/d397_debug_interactive.log 並寫入 args.permission_mode，違反「無 D397-DEBUG / debug_log 殘留」驗收條件。已在 d3ce596850 移除；commit 前以 grep 確認無 d397_debug/D397-DEBUG/debug_log 殘留。
- CI NEWFAIL（run 53167174907，head d3ce596850）：d181_terminal_text::background_log_is_filtered_only_on_a_terminal 與 d248_background_worktree l4 系列 wait_for 逾時。根因：attach.rs 將 follow_log（日誌顯示）移到 conversation_id 檢查之後，導致沒有 conversation_id 的背景紀錄 attach 不先印日誌直接報錯退出，且 attach/--resume 啟動順序變更導致會話狀態回到最初目錄時逾時。已將 follow_log 改回與 main 一致（同步顯示日誌，置於 conversation_id 檢查之前），並移除重複區塊（733d6584dc）。
- CI NEWFAIL（run 53167174907，續）：d248_background_worktree l4/l5 因 apply_mode_with_notice 的 RecordedModeState::Absent 分支強制設為 Manual，覆寫設定檔 defaultMode（bypassPermissions），使背景 worker 的 bash/write 工具呼叫被「Manual mode: per-call approval required」拒絕，導致 git worktree add -b foo 後不 commit（refs/heads/foo 仍等於 main）與 bash("env") 被拒。已改為 Absent 時不覆寫，保留 settings defaultMode（aea0ec1ff3）。
- CI lint FAIL（run 53122236996）：interactive_loop 行數超標，已在 7f76b5664d 移除重複寫回並以 --write-baseline 下修 scripts/module-baseline.json，同一 commit 提交。

驗收條件：cargo test -p oh-my-moda-cli --test it d397_ 6/6 PASS；d181_terminal_text 10/10 PASS；d248_background_worktree 20/20 PASS（GitHub QUICK PASS）；無 D397-DEBUG / debug_log 殘留（grep 已確認）；module_lint MODULE-LINT OK。
