**Task ID:** D-413
**PR:** #1166 https://github.com/wusung/oh-my-moda/pull/1166
**分支：** D-413-swe-20262796
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-413-swe-20262796
**Head：** 65e2dc92e1036ff651eda0df765966cf5e439404
**標題：** 與 main 合併並解決 tests/it/main.rs 模組清單衝突，重推 PR #1166
**開立：** task_pr.py 2027-01-01 17:34:41（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-413
**分支:** D-413-swe-20262796
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-413-swe-20262796
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-413-verify-fail.md
**原 PR 紀錄:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-413-merge-platform.md

`git log --oneline main..HEAD`：
65e2dc92e1 Merge branch 'main' into D-413-swe-20262796

本次修正與原因：推進器退回 PR #1166（head e860dff432 與 main 衝突）。在 worktree 內執行 `git merge main`（不 rebase／force），唯一內容衝突在 `oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs` 模組清單（分支側 d413_skill_script、main 側 d382～d419 預留註記），以 Edit 工具依字母序並存解決。已 commit 並同步筆記 docs/notes/swe/D-413.md（swe-20262942 結果、根因、教訓）。`quick_test test oh-my-moda-cli d413` GitHub run 53119470501 QUICK PASS（11 passed，0 failed）。本次重推同步了 main 最新內容（cd8a687db4）。

驗收條件：PR 與 main 可合併（無衝突）；相關測試通過；由 pr-merge.sh 以 `gh pr merge` 合併（不由 swe 直接執行 gh）。不合併、不刪除 worktree、不 prompt platform。

**大量刪除：** crates/ 淨刪 413 行（新增 387），因 D-413 技能不再直接執行腳本：刪除 skills.rs 的 execute_skill、腳本解析與逾時機制，移除 SkillDefinition 的 script_path／timeout 欄位與 DEFAULT／MAX_TIMEOUT_SECS 常數，刪除 skills/tests.rs 腳本執行斷言與顯式清單註冊，並將 top_level_skill.rs 的腳本執行分支改為僅顯示技能內建命令原文（不執行）。以上均為本任務預期變更，非解衝突蓋掉主幹程式碼。
