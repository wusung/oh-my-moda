**Task ID:** D-407
**PR:** #1154 https://github.com/wusung/oh-my-moda/pull/1154
**分支：** D-407-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-407-swe-20262792
**Head：** 2b7ca9e10ea1a430d165fbb3ad65ea6617e157f7
**標題：** 修正與 main 合併後的重複模組宣告並重推 PR #1154
**開立：** task_pr.py 2027-01-02 16:56:52（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-407
**分支:** D-407-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-407-swe-20262792
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-407-swe-20263112.md
**原 PR 紀錄:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-407-merge-platform.md

本次修正：PR #1154 與 main 衝突（退回原因「衝突」，分類實作缺陷，見 D-407-verify-fail.md）。在 worktree 執行 `git merge main`（不 rebase／force），合併為 ab71e932a7；main 現為 HEAD 祖先。隨後發現 tests/it/main.rs 有重複的 `mod d408_subagent_send;`（merge 自動合併未檢測），導致 `cargo test` 編譯失敗 `error[E0428]: the name d408_subagent_send is defined multiple times`；已移除重複行並提交 2b7ca9e10e。D-407 功能變更（技能 frontmatter 布林欄位接受 true/yes/on/1，不分大小寫，可加引號；欄位有寫但非真值一律為否；user-invocable 留空視為否）與 d407_skill_flags 測試已完整保留。

`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-407-swe-20262792 log --oneline main..HEAD`:
2b7ca9e10e D-407: 移除 tests/it/main.rs 重複的 mod d408_subagent_send
54995d9283 D-407: 記錄與 main 合併並準備重推 PR #1154
ab71e932a7 Merge branch 'main' into D-407-swe-20262792
a6bd52a5f0 D-407: 解決與 main 的合併衝突並重推 PR #1154
aec2f44699 Merge branch 'main' into D-407-swe-20262792
5707e93111 D-407: 解決與 main 的合併衝突並重推 PR #1154
a62ef01907 Merge branch 'main' into D-407-swe-20262792
ca00030733 Merge branch 'main' into D-407-swe-20262792
52f56d2e5a D-407: 解決與 main 的合併衝突並補記筆記
bb8d26d896 Merge branch 'main' into D-407-swe-20262792
fb380e5df7 Merge branch 'main' into D-407-swe-20262792
4bb484c790 D-407: 解決與 main 的合併衝突並補記筆記
43b0342ea4 D-407: 解決與 main 的合併衝突並補記筆記
37be332fa1 Merge branch 'main' into D-407-swe-20262792
11df748b2d Merge branch 'main' into D-407-swe-20262792
6ae3bf0485 D-407: 技能布林欄位接受 yes、on、1
e7aae7fb40 D-407: 技能布林欄位的重現測試

驗收條件：`git merge main` 解決衝突並提交（HEAD 2b7ca9e10e，main 已為 HEAD 祖先）；`quick_test.py test oh-my-moda-cli d407_` QUICK PASS（run 53274820147，2 passed）。重推同一張 PR #1154，供 review 重審新 head；不合併、不移除 worktree。
