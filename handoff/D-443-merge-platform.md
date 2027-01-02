**Task ID:** D-443
**PR:** #1186 https://github.com/wusung/oh-my-moda/pull/1186
**分支：** D-443-swe-20262788
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-443-swe-20262788
**Head：** 6365ad16fd1eda0da9926ea07728c4ef11d61d0c
**標題：** 游標在 No 時 Shift+Tab 不再核准
**開立：** task_pr.py 2027-01-02 11:10:04（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-443
**分支:** D-443-swe-20262788
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-443-swe-20262788
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-443-swe-20262850.md

本次修正（重推 PR #1186）：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/D-443-swe-20262788 內執行 `git merge main`（不 rebase／force），解決 PR #1186 與 main 的衝突，同時保留 D-443 與 SA-441/main 的語義：

- menu.rs：同時保留 `deny_item`（D-443：游標在拒絕項 `No` 時 `Shift+Tab` 不選定任何項目）與 `amend_on_back_tab`（SA-441：Bash 第 1 項 `Yes` 時 `Shift+Tab` 開始輸入附加說明）。
- dialog.rs：選單建構同時寫入 `deny_item` 與 `amend_on_back_tab`。
- cli tests/it/main.rs：同時登記 `d420_session_start_long` 與 `d443_back_tab_on_no` 測試模組（字母序）。
- docs/notes/swe/D-443.md：補 `## 2027-01-02 swe-20263062` 節（結果、根因、教訓；引用 D-443-verify-fail.md 退回原因）。

`git log --oneline main..HEAD`:
6365ad16fd D-443: 以 git merge main 解決 PR #1186 衝突，重推可合併
320f47ab2d Merge branch 'main' into D-443-swe-20262788
973f87c868 Merge branch 'main' into D-443-swe-20262788
5e7856ad41 D-443: 以 git merge main 解決 PR #1186 衝突
3db011df33 Merge branch 'main' into D-443-swe-20262788
1b020b6895 D-443: 合入 main 並解決 PR #1186 衝突
c1490ec5e6 D-443: 游標在 No 時 Shift+Tab 不核准、不切模式

驗收條件（D-443-merge-platform.md / PR #1186）：游標在 `No` 時 `Shift+Tab` 不核准、不切換模式；每一種詢問都登記拒絕項，游標在該項時 `Shift+Tab` 不選定任何項目；輸入說明文字時按下也一樣；游標在其他位置時行為不變。刻意比 Claude Code 嚴格（PM 定案，REQ-407）。

驗證結果：
- oh-my-moda-cli check：QUICK PASS local 6365ad16f
- oh-my-moda-cli d443_back_tab_on_no：QUICK PASS https://github.com/wusung/oh-my-moda/actions/runs/53239489341（1 passed）
- oh-my-moda-ui --lib d443_back_tab_on_the_deny_item：QUICK PASS https://github.com/wusung/oh-my-moda/actions/runs/53239728485（1 passed）
- oh-my-moda-agent --lib d443_every_dialog_guards_its_no_item：QUICK PASS https://github.com/wusung/oh-my-moda/actions/runs/53239893161（1 passed）
