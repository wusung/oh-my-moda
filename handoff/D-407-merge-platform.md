**Task ID:** D-407
**PR:** #1154 https://github.com/wusung/oh-my-moda/pull/1154
**分支：** D-407-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-407-swe-20262792
**Head：** 43b0342ea4d2a66ae5c3cf7370b267c8c7a00b56
**標題：** 技能布林欄位接受 yes、on、1
**開立：** task_pr.py 2027-01-01 06:22:02（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-407
**分支:** D-407-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-407-swe-20262792

本次修正：PR #1154 與 main 衝突（head 11df748b2d），GitHub 無法合併；依 D-407-verify-fail.md 退回，原因「衝突」，分類實作缺陷。已在 worktree 執行 `git merge main`（不 rebase／force），合併提交為 37be332fa1；全檔掃描無 `<<<<<<<`/`>>>>>>>` 殘留；D-407 變更（技能 frontmatter 布林欄位接受 true/yes/on/1，不分大小寫，可加引號；欄位有寫但非真值一律為否；user-invocable 留空視為否）已完整保留。補記筆記 docs/notes/swe/D-407.md。

驗收條件：`git merge main` 解決衝突並提交；`quick_test.py test oh-my-moda-cli d407_skill_flags` QUICK PASS（run 53046119242，2 passed）；`quick_test.py test oh-my-moda-agent --lib d407_boolean_fields` QUICK PASS（run 53047072048，1 passed）。重推同一張 PR #1154，供 review 重審新 head；不合併、不移除 worktree。

`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-407-swe-20262792 log --oneline main..HEAD`:
43b0342ea4 D-407: 解決與 main 的合併衝突並補記筆記
37be332fa1 Merge branch 'main' into D-407-swe-20262792
11df748b2d Merge branch 'main' into D-407-swe-20262792
6ae3bf0485 D-407: 技能布林欄位接受 yes、on、1
e7aae7fb40 D-407: 技能布林欄位的重現測試

🤖 Generated with [Claude Code](https://claude.com/claude-code)
