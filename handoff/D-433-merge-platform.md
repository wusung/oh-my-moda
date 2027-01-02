**Task ID:** D-433
**PR:** #1190 https://github.com/wusung/oh-my-moda/pull/1190
**分支：** D-433-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-433-swe-20262792
**Head：** 75f5c643e6099df121a8853e7ee424fab7315a9b
**標題：** D-433: 與 main 合併並解決衝突，還原 handoff/，重推 PR #1190
**開立：** task_pr.py 2027-01-02 11:36:01（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: D-433
分支: D-433-swe-20262792
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-433-swe-20262792
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/D-433-swe-20263067.md

本次修正（僅修本任務問題；未順手修其他任務）：

1. 在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/D-433-swe-20262792 執行 `git merge main`，將最新 main 併入分支 D-433-swe-20262792，解決測試清單錨點檔 `oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs` 與兩個 sandbox/credentials/placeholder 測試檔的合併衝突（不 rebase；保留雙側測試）。
2. 以 `git checkout main -- <檔案>` 逐檔還原 handoff/，使 `git diff main -- handoff/` 為空（task_guard GUARD PASS，PR diff 不含交接單改動）。
3. 將 main 推進後的非本任務產品檔（DEPLOYMENTS.md 等）同步至 main 版本，使 `git diff main HEAD` 僅含 D-433 本任務檔。
4. 補 docs/notes/swe/D-433.md `## 2027-01-02 swe-20263067` 筆記（結果、根因、教訓）。

驗收條件：
- 與 main 無衝突，可合併（`git diff main -- handoff/` 為空；task_guard GUARD PASS）。
- 本機 `quick_test.py check oh-my-moda-cli` QUICK PASS（commit 75f5c643e6）。
- GitHub `quick_test.py test oh-my-moda-cli d433_` QUICK PASS（7 passed, 0 failed；run 53242519828）。
- scope 限於 SSH、Claude Code 與 ommd 的憑證位置；其他服務由 D-437 處理。

`git log --oneline main..HEAD`:
75f5c643e6 D-433: 與 main 合併並解決衝突，還原 handoff/，僅保留 D-433 本任務檔，補 2027-01-02 swe-20263067 修正筆記
05384c837a D-433: 對齊 handoff/D-433-merge-platform.md 與 main 版本，使 git diff main -- handoff/ 為空
15eebb40d9 D-433: 同步非本任務產品檔至 main 版本，使 PR diff 僅含 D-433 本任務檔
fb97fe825e D-433: 同步 handoff/ 與 main 對齊，使 git diff main -- handoff/ 為空，重推 PR #1190
35d8af4532 Revert "Merge branch 'main' into D-433-swe-20262792"
2c23e0825c Merge branch 'main' into D-433-swe-20262792
46b482ac82 D-433: 與 main 合併並解決衝突，還原 handoff/ 與 main 對齊（git diff main --handoff/ 為空），重推 PR #1190
afcfd8b7b0 D-433: 還原 handoff/D-433-verify-fail.md 與 main 對齊
b00f5b6e4e D-433: 補 2027-01-02 swe-20263052 修正筆記（結果、根因、教訓）
67a2fe5a07 D-433: 移除 merge main 帶入的非本任務檔，使 PR diff 僅含本任務檔案
dba8f23457 D-433: 還原 handoff/ 與 main 對齊，使 git diff main -- handoff/ 為空
cf350ba851 D-433: 與 main 合併並解決衝突，還原 handoff/，使 git diff main -- handoff/ 為空
2f3b8831ca D-433: 同步 handoff/ 與 main 對齊，使 git diff main -- handoff/ 為空
02dcf9e7d7 D-433: 與 main 合併並解決衝突，還原 handoff/，補 swe-20263040 修正筆記
023a37e53d D-433: 與 main 合併並解決衝突，還原 handoff/，補 swe-20263037 修正筆記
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

🤖 Generated with [Claude Code](https://claude.com/claude-code)
