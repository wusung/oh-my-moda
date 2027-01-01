**Task ID:** D-397
**PR:** #1214 https://github.com/wusung/oh-my-moda/pull/1214
**分支：** D-397-swe-20262906
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-397-swe-20262906
**Head：** d3ce59685010f43d092c9803bebf4f43a6c4d87b
**標題：** D-397: 修正 attach/respawn 權限模式寫回競態並移除診斷輸出
**開立：** task_pr.py 2027-01-02 00:37:57（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID：D-397
分支：D-397-swe-20262906
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/D-397-swe-20262906
交接單路徑：/home/ubuntu/Workspace/oh-my-moda/handoff/D-397-swe-20263008.md
git log --oneline main..HEAD：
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
- review agent FAIL（head d10a267d70）：interactive.rs:60-63 每次進入互動模式就建立 /tmp/d397_debug_interactive.log 並寫入 args.permission_mode，違反「無 D397-DEBUG / debug_log 殘留」驗收條件，且與 PR 說明「interactive.rs:移除 D-397 除錯輸出」矛盾。根因：d10a267d70 訊息宣稱移除全部 D-397 診斷輸出，實際 diff 卻在 interactive_loop 入口新增該寫入（4 行），commit 前未以 grep 掃描殘留。
- 修正：移除該區塊；d397_attach_mode 6/6 測試於 GitHub run 53166754443 QUICK PASS；module_lint MODULE-LINT OK（scripts/module-baseline.json 中 interactive.rs::interactive_loop 197→195，已同一 commit 下修）。
- docs/notes/swe/D-397.md 尾部附 `## 2027-01-02 swe-20263008` 章節：結果（引用 D-397-verify-fail.md 退回項目）、根因、教訓。

驗收條件：cargo test -p oh-my-moda-cli --test it d397_ 6/6 PASS；無 D397-DEBUG / debug_log 殘留；6/6 測試綠燈。
