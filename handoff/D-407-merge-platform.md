**Task ID:** D-407
**PR:** #1154 https://github.com/wusung/oh-my-moda/pull/1154
**分支：** D-407-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-407-swe-20262792
**Head：** a6bd52a5f0023b22ddeb26d1d22da16712626b13
**標題：** 解決與 main 的合併衝突並重推 PR #1154
**開立：** task_pr.py 2027-01-02 16:20:20（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-407
**分支:** D-407-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-407-swe-20262792
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-407-swe-20262855.md
**原 PR 紀錄:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-407-merge-platform.md

本次修正：PR #1154 與 main 衝突（退回原因「衝突」，分類實作缺陷，見 D-407-verify-fail.md）。在 worktree 執行 `git merge main`（不 rebase／force），衝突於 oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs（d407_skill_flags 與 d408_subagent_send 並存，依字母序），已解決並提交；無衝突標記殘留。main 隨後再度前進，已再次 `git merge main` 並提交（HEAD aec2f44699，main 已為 HEAD 祖先，可合併）。補記 docs/notes/swe/D-407.md swe-20262976 筆記。D-407 功能變更（技能 frontmatter 布林欄位接受 true/yes/on/1，不分大小寫，可加引號；欄位有寫但非真值一律為否；user-invocable 留空視為否）已完整保留。

`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-407-swe-20262792 log --oneline main..HEAD`:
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

驗收條件：`git merge main` 解決衝突並提交（HEAD aec2f44699，main 已為 HEAD 祖先）；`quick_test.py test oh-my-moda-cli d407_skill_flags` QUICK PASS（run 53134021532，2 passed）。重推同一張 PR #1154，供 review 重審新 head；不合併、不移除 worktree。

Co-Authored-By: Claude Code <noreply@anthropic.com>
