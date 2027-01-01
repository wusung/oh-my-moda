**Task ID:** D-433
**PR:** #1190 https://github.com/wusung/oh-my-moda/pull/1190
**分支：** D-433-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-433-swe-20262792
**Head：** 7aa05f02843b70d5b1ecfa4865276acd8851194d
**標題：** D-433: 修正 PR #1190 與 main 衝突，還原 handoff/ 後重推
**開立：** task_pr.py 2027-01-02 05:49:57（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: D-433
分支: D-433-swe-20262792
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-433-swe-20262792
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/D-433-swe-20263033.md

重推 PR #1190，再次修正與 main 的合併衝突（main 已由 pump 規則 11 推進；退回原因：衝突；merge-guard 曾因 task PR 改動 handoff/ 而 FAIL）。

本次修正（僅修本任務問題；未順手修其他任務）：
- 以 `git merge main` 將最新 main 併入分支，解決 oh-my-moda-cli/tests/it/main.rs 測試清單錨點檔與兩個 sandbox/credentials/placeholder 測試檔的合併衝突（不 rebase；保留雙側測試）。
- 以 `git checkout main -- <檔案>` 還原 handoff/，使 PR diff 不含交接單改動（`git diff main -- handoff/` 為空；task_guard GUARD PASS）。
- 補 docs/notes/swe/D-433.md `## 2027-01-02 swe-20263033` 筆記（結果、根因、教訓）。

`git log --oneline main..HEAD`:
7aa05f0284 D-433: 與 main 合併並解決衝突，還原 handoff/，補 swe-20263033 修正筆記
e63acae7af D-433: 重新與 main 合併並解決衝突（main 已由 pump 規則 11 推進）
6391c6c649 D-433: 解決與 main 衝突，還原 handoff/ 與 docs/usage.md 為 main 版，補 swe-20262968 筆記
77d7027443 D-433: 還原 handoff/ 與 docs/usage.md 為 main 版，使 task PR diff 不含交接單改動
ef662090b1 D-433: 將 main 併入並解決與 main 的衝突；補寫 swe-20262929 修正筆記
b85cc143cb D-433: 合併 main 並解決測試清單錨點檔衝突
72a5ea5461 D-433: 還原 handoff/ 與 main 一致，讓 task PR diff 不含交接單改動
594dee1756 D-433: 還原 handoff/ 與 main 一致，讓 task PR diff 不含交接單改動
e7b661cc60 D-433: 將 main 併入並解決測試清單錨點檔合併衝突
92206aabcf D-433: 將 main 併入並解決測試清單錨點檔合併衝突
e785618444 D-433: 解決與 main 的測試清單錨點檔合併衝突
edd623e42d Merge branch 'TESTLIST-anchors' into D-433-swe-20262792
5d50986746 Merge branch 'main' into D-433-swe-20262792
ad5d1da32d D-433: 明列的 ~/.ssh 子路徑仍可寫的測試
b2daf76303 D-433: 沙箱擋住建立不存在的憑證與授權檔
56aa4fdaba D-433: 沙箱可建立不存在的憑證檔的重現測試

驗收條件：
- 與 main 無衝突，可合併（退回檔所述 handoff/ 改動已還原；task_guard GUARD PASS）。
- oh-my-moda-cli d433_ 整合測試 7 項通過、0 失敗（QUICK PASS：https://github.com/wusung/oh-my-moda/actions/runs/53204470576）。
- scope 限於 SSH、Claude Code 與 ommd 的憑證位置；其他服務由 D-437 處理。
