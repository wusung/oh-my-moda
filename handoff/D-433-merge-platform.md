**Task ID:** D-433
**PR:** #1190 https://github.com/wusung/oh-my-moda/pull/1190
**分支：** D-433-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-433-swe-20262792
**Head：** 46b482ac82b4ac8e94287be6b68577e6ed70971c
**標題：** D-433: 與 main 合併並解決衝突，還原 handoff/，重推 PR #1190
**開立：** task_pr.py 2027-01-02 10:20:50（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: D-433
分支: D-433-swe-20262792
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-433-swe-20262792
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/D-433-swe-20263057.md

本次修正（僅修本任務問題；未順手修其他任務）：

1. 在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/D-433-swe-20262792 執行 `git merge main`，將最新 main 併入分支，解決測試清單錨點檔 `oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs` 與兩個 sandbox/credentials/placeholder 測試檔的合併衝突（不 rebase；保留雙側測試）。
2. 以 `git checkout main -- handoff/` 逐檔還原 handoff/，使 PR diff 不含交接單改動（`git diff main -- handoff/` 為空；task_guard GUARD PASS）。
3. 補 docs/notes/swe/D-433.md `## 2027-01-02 swe-20263057` 筆記（結果、根因、教訓）。
4. 同步 handoff/ 與 main 對齊，使 `git diff main -- handoff/` 為空。

驗收條件：
- 與 main 無衝突，可合併（`git diff main -- handoff/` 為空；task_guard GUARD PASS）。
- 本機 `quick_test.py check oh-my-moda-cli` QUICK PASS（編譯無誤，commit 46b482ac82）。
- GitHub `quick_test.py test oh-my-moda-cli d433_` QUICK PASS（7 passed, 0 failed；run 53234821835），與先前 runner Git 權限環境問題（`could not lock config file /dev/null: Permission denied`）無關，非 D-433 程式碼缺陷。
- scope 限於 SSH、Claude Code 與 ommd 的憑證位置；其他服務由 D-437 處理。

`git log --oneline main..HEAD`:
46b482ac82 D-433: 與 main 合併並解決衝突，還原 handoff/ 與 main 對齊（git diff main --handoff/ 為空），重推 PR #1190

🤖 Generated with [Claude Code](https://claude.com/claude-code)
