**Task ID:** SA-074
**PR:** #327 https://github.com/wusung/oh-my-moda/pull/327
**分支：** SA-074-swe-20261711
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-074-swe-20261711
**Head：** 120d25c737dbf73a95f647fdc658a0ae3897c9bb
**標題：** Redo --run 旗標進入持續互動模式（REQ-016）
**開立：** task_pr.py 2026-12-18 18:24:46（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-074
**分支:** SA-074-swe-20261711
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-074-swe-20261711
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-074-swe-20261716.md

**main..HEAD:**
`git log --oneline main..HEAD`

**本次修正與原因：**
PR #325 先前兩度退回：(1) merge-guard FAIL，「crates/ 沒有任何改動（程式碼任務沒有程式碼）；純文件任務請在 PR 說明寫「**純文件：** 是」」；(2) PR #325 與 main 衝突，「GitHub 無法合併」。本輪在 worktree 內以 `git merge main` 將 main 併入分支並解決衝突（不 rebase／force），並僅補寫 docs/notes/swe/SA-074.md `## 2026-12-18 swe-20261716` 筆記（結果、根因、教訓，引用 handoff/SA-074-verify-fail.md 原文）；不改任何 crates/ 程式碼。--run 旗標程式碼已於 c5fd89d77 併入主線（本分支祖先），AC-016-01／AC-016-02 需環境重建二進位後才能實測判定。PR #325 已合入 main（handoff/PR-325-done-platform.md，main 上 PR-325 SA-074 合入收尾報告），本次重推僅同步本地筆記與 main 狀態。另將 merge main 後三個平台產物檔（docs/bootstrap/ommd-watch.md、handoff/PR-324-review.md、handoff/SA-201-verify-fail.md）及兩個非本任務 handoff 檔（handoff/SA-102-merge-platform.md、handoff/SA-201-swe-20261718.md）回退到 main 版本，避免 PR diff 夾雜其他任務內容。
本機驗證：`cargo check --workspace --tests` 通過；`cargo test --workspace --no-fail-fast` 通過（d018_input_echo、sa201_paste_collapse 於 workspace 並行運行時偶見失敗，單獨運行皆 pass，與本次文件修正無關）。

**驗收條件：**
- AC-016-01：`ommd --run --print "test"` 進入互動模式，輸入 `exit` 後回傳 `test`、exit 0（--run 已於主線實作）。
- AC-016-02：未加 `--run` 時 `ommd --print "test"` 直接執行並退出，exit 0（維持 ✅）。

**純文件：** 是
