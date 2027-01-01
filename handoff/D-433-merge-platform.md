**Task ID:** D-433
**PR:** #1190 https://github.com/wusung/oh-my-moda/pull/1190
**分支：** D-433-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-433-swe-20262792
**Head：** e7b661cc6035b59da5f90e94f59246461941405d
**標題：** 沙箱擋住建立不存在的憑證與授權檔
**開立：** task_pr.py 2027-01-01 10:06:06（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-433
**分支:** D-433-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-433-swe-20262792

修正 PR #1190 與 main 的合併衝突（退回原因：衝突，分類實作缺陷；參考 handoff/D-433-verify-fail.md）。

本次修正：
- 在 worktree D-433-swe-20262792 以 `git merge main` 將最新 main 併入分支（不 rebase），解決測試清單錨點檔 `oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs` 的合併衝突（d420/sa415 與 d433 mod 並存）。
- 僅修本任務問題；未順手修其他任務。
- 補 2027-01-01 swe-20262854 筆記（docs/notes/swe/D-433.md）：結果、根因、教訓。

`git log --oneline main..HEAD`:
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
- 與 main 無衝突，可合併（退回檔所述衝突已解決）。
- oh-my-moda-cli d433_ 整合測試 7 項通過、0 失敗（QUICK PASS，run 53073142989）。
- scope 限於 SSH、Claude Code 與 ommd 的憑證位置；其他服務由 D-437 處理。
