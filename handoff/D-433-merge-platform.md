**Task ID:** D-433
**PR:** #1190 https://github.com/wusung/oh-my-moda/pull/1190
**分支：** D-433-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-433-swe-20262792
**Head：** 594dee1756a73ca7ec15e08faecb16ceae3bb124
**標題：** D-433 還原 handoff/ 與 main 一致，讓 task PR diff 不含交接單改動
**開立：** task_pr.py 2027-01-01 11:28:12（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: D-433
分支: D-433-swe-20262792
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-433-swe-20262792
PR: #1190（同一張 PR 更新，重新 review）

修正 PR #1190 merge-guard FAIL（retract 原因：task PR 改動 handoff/，參考 handoff/D-433-verify-fail.md「task PR 不得改 handoff/（交接單只在主 tree 維護，經 PR 帶入會讓本機 main 無法同步）：…——請 git checkout <merge-base> -- handoff/ 還原後重推」）。

本次修正（僅修本任務問題；未順手修其他任務）：
- 以 `git checkout main -- <檔>` 將 handoff/ 所有與 main 異動的檔還原到與 main 相同內容，使 PR diff 不含交接單改動（`git diff main -- handoff/` 為空）。
- 本地以 task_guard.py 驗證：GUARD PASS D-433-swe-20262792 crates/ +1803 −145。
- 補 docs/notes/swe/D-433.md `## 2027-01-01 swe-20262879` 筆記（結果、根因、教訓）。
- 與 main 的測試清單錨點檔合併衝突已在先前輪以 `git merge main` 解決（不 rebase）。

`git log --oneline main..HEAD`:
594dee1756 D-433: 還原 handoff/ 與 main 一致，讓 task PR diff 不含交接單改動
e7b661cc60 D-433: 將 main 併入並解決測試清單錨點檔合併衝突
92206aabcf D-433: 將 main 併入並解決測試清單錨點檔合併衝突
e785618444 D-433: 解決與 main 的測試清單錨點檔合併衝突
edd623e42d Merge branch 'TESTLIST-anchors' into D-433-swe-20262792
5d50986746 Merge branch 'main' into D-433-swe-20262792
07e207d154 TESTLIST: 測試清單加分隔行，避免各任務相鄰插入而衝突
ad5d1da32d D-433: 明列的 ~/.ssh 子路徑仍可寫的測試
b2daf76303 D-433: 沙箱擋住建立不存在的憑證與授權檔
56aa4fdaba D-433: 沙箱可建立不存在的憑證檔的重現測試

驗收條件：
- 與 main 無衝突，可合併（退回檔所述 handoff/ 改動已還原；task_guard GUARD PASS）。
- oh-my-moda-cli d433_ 整合測試 7 項通過、0 失敗（QUICK PASS）。
- scope 限於 SSH、Claude Code 與 ommd 的憑證位置；其他服務由 D-437 處理。
