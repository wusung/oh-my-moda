**Task ID:** D-413
**PR:** #1166 https://github.com/wusung/oh-my-moda/pull/1166
**分支：** D-413-swe-20262796
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-413-swe-20262796
**Head：** 092c6c718cc2058f1bdf787aa65c5a4fa56714d4
**標題：** 叫用技能不再直接執行腳本（與 main 解衝突後重推）
**開立：** task_pr.py 2027-01-01 06:52:47（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-413
**分支:** D-413-swe-20262796
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-413-swe-20262796
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-413-verify-fail.md
**原 PR 紀錄：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-413-merge-platform.md

`git log --oneline main..HEAD`：
092c6c718c D-413: 與 main 解衝突，同步主線後重推 PR #1166
6b807f599a Merge branch 'main' into D-413-swe-20262796
616d550e0f D-413: 還原 changelog（由 rel-pm 維護）
e463382105 D-413: 使用說明與筆記
e0e1f8aef7 D-413: 使用者叫用技能不再直接執行腳本
7aaafddb58 D-413: 使用者叫用技能不得直接執行腳本的測試（修正前失敗）

本次修正與原因：推進器退回 PR #1166，退回原因「衝突」（分支與 main 無法合併，GitHub 無法合併）。在 worktree 內執行 `git merge main`（不 rebase／force），唯一內容衝突在 `oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs`（模組註冊行 `mod d413_skill_script;` 與 `mod d378_plans_dir_scope;`），兩行皆保留並置於字母序位置；附上本輪筆記 `docs/notes/swe/D-413.md`（根因、教訓）。已 commit `092c6c718c`，本機 `cargo check -p oh-my-moda-agent --tests` QUICK PASS（local 092c6c718），GitHub `quick_test.py test oh-my-moda-agent --lib` QUICK PASS（run 53050921156，1728 項通過，0 失敗）。

驗收條件：PR 與 main 可合併（無衝突）；相關測試通過；由 pr-merge.sh 以 `gh pr merge` 合併（不由 swe 直接執行 gh）。不合併、不刪除 worktree、不 prompt platform。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
