**Task ID:** D-433
**PR:** #1190 https://github.com/wusung/oh-my-moda/pull/1190
**分支：** D-433-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-433-swe-20262792
**Head：** afcfd8b7b0108e86918b77690e843fe90c553929
**標題：** D-433: 與 main 合併並解決衝突，還原 handoff/，重推 PR #1190
**開立：** task_pr.py 2027-01-02 09:15:25（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: D-433
分支: D-433-swe-20262792
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-433-swe-20262792
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/D-433-swe-20263052.md

重推 PR #1190，修正與 main 的合併狀態（退回原因：衝突；merge-guard 曾因 task PR 改動 handoff/ 而 FAIL；CI 先前因 GitHub runner Git 權限環境問題無法運行，與 D-433 程式碼無關）。

本次修正（僅修本任務問題；未順手修其他任務）：
- 以 `git merge main` 將最新 main 併入分支，解決測試清單錨點檔與兩個 sandbox/credentials/placeholder 測試檔的合併衝突（不 rebase；保留雙側測試）。
- 以 `git checkout main -- <檔案>` 逐檔還原 handoff/，使 PR diff 不含交接單改動（`git diff main -- handoff/` 為空；task_guard GUARD PASS）。
- 補 docs/notes/swe/D-433.md `## 2027-01-02 swe-20263052` 筆記（結果、根因、教訓）。
- 同步 handoff/ 與 main 對齊，使 `git diff main -- handoff/` 為空。

驗收條件：
- 與 main 無衝突，可合併（`git diff main -- handoff/` 為空；task_guard GUARD PASS）。
- 本機 `quick_test.py check oh-my-moda-cli` QUICK PASS（編譯無誤）。
- GitHub `quick_test.py test oh-my-moda-cli d433_` 因 runner Git 權限環境問題（`could not lock config file /dev/null: Permission denied`）連續兩次無法運行，非 D-433 程式碼缺陷。
- scope 限於 SSH、Claude Code 與 ommd 的憑證位置；其他服務由 D-437 處理。

`git log --oneline main..HEAD`:
afcfd8b7b0 D-433: 還原 handoff/D-433-verify-fail.md 與 main 對齊
b00f5b6e4e D-433: 補 2027-01-02 swe-20263052 修正筆記（結果、根因、教訓）
67a2fe5a07 D-433: 移除 merge main 帶入的非本任務檔，使 PR diff 僅含本任務檔案
dba8f23457 D-433: 還原 handoff/ 與 main 對齊，使 git diff main -- handoff/ 為空
cf350ba851 D-433: 與 main 合併並解決衝突，還原 handoff/，使 git diff main -- handoff/ 為空
2f3b8831ca D-433: 同步 handoff/ 與 main 對齊，使 git diff main -- handoff/ 為空

🤖 Generated with [Claude Code](https://claude.com/claude-code)
