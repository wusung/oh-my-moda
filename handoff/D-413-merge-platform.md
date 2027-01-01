**Task ID:** D-413
**PR:** #1166 https://github.com/wusung/oh-my-moda/pull/1166
**分支：** D-413-swe-20262796
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-413-swe-20262796
**Head：** ab2d206cab518caa1a59b5108ac81b18efb23997
**標題：** 叫用技能不再直接執行腳本（與 main 解衝突後重推）
**開立：** task_pr.py 2027-01-01 08:09:33（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-413
**分支:** D-413-swe-20262796
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-413-swe-20262796
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-413-verify-fail.md
**原 PR 紀錄：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-413-merge-platform.md

`git log --oneline main..HEAD`：
ab2d206ca D-413: 附 merge-guard 修正筆記；crates/ 淨刪 413 行為本任務預期（技能不再直接執行腳本），PR 說明補「大量刪除」理由
092c6c718c D-413: 與 main 解衝突，同步主線後重推 PR #1166
6b807f599a Merge branch 'main' into D-413-swe-20262796
616d550e0f D-413: 還原 changelog（由 rel-pm 維護）
e463382105 D-413: 使用說明與筆記
e0e1f8aef7 D-413: 使用者叫用技能不再直接執行腳本
7aaafddb58 D-413: 使用者叫用技能不得直接執行腳本的測試（修正前失敗）

本次修正與原因：推進器退回 PR #1166，merge-guard FAIL（head 092c6c718c），退回原因「crates/ 淨刪除 413 行，疑似解衝突蓋掉主幹既有程式碼」。確認 crates/ 淨刪 413 行全來自本任務預期程式碼（commit e0e1f8aef7：移除 skills.rs 的 execute_skill、腳本解析、逾時與 ETXTBSY 重試；SkillDefinition 不再有 script_path、timeout；skills/tests.rs 斷言隨之移除），merge-base＝main（90b31cd57d），不存在 git 衝突。本次只補 PR 說明的「**大量刪除：** <理由>」，無程式碼變更；附上本輪筆記 docs/notes/swe/D-413.md（根因、教訓）。已 commit ab2d206cab，GitHub quick_test.py test oh-my-moda-agent skill QUICK PASS（run 53059728305，23 項通過，0 失敗）。

驗收條件：PR 與 main 可合併（無衝突）；相關測試通過；由 pr-merge.sh 以 `gh pr merge` 合併（不由 swe 直接執行 gh）。不合併、不刪除 worktree、不 prompt platform。

**大量刪除：** crates/ 淨刪 413 行（新增 387），因 D-413 技能不再直接執行腳本：刪除 skills.rs 的 execute_skill、腳本解析與逾時機制，移除 SkillDefinition 的 script_path／timeout 欄位與 DEFAULT／MAX_TIMEOUT_SECS 常數，刪除 skills/tests.rs 腳本執行斷言與顯式清單註冊，並將 top_level_skill.rs 的腳本執行分支改為僅顯示技能內建命令原文（不執行）。以上均為本任務預期變更，非解衝突蓋掉主幹程式碼。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
