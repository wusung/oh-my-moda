**Task ID:** SA-210
**PR:** #63 https://github.com/wusung/oh-my-moda/pull/63
**分支：** SA-210-swe-1167
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-1167
**Head：** 8d7ec94148a35567fd05e1449168621f01485175
**標題：** SA-210: Add missing unicode-width dependency to fix CI cargo build failure
**開立：** task_pr.py 2026-12-12 07:04:53（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-210
分支: SA-210-swe-1167
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-1167
交接單路徑: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-210-merge-platform.md

git log --oneline main..HEAD (僅列非合併的 SA-210 相關提交，其餘為與 main 的合併同步):
8d7ec941 SA-210: Add missing unicode-width dependency to CLI crate
482903d9 SA-210: Resolve conflicts with main for task PR re-push
5554ff56 SA-210: Remove SA-001.sh to avoid bash lint failure
f9d6fc15 SA-210: Fix welcome screen width and remove duplicate directory
5bf462f3 SA-210: Resolve conflicts and prepare to fix merge-guard by removing .sh files
6f82e219 Merge branch 'main' into SA-210-swe-1167

改了哪些檔與原因:
- oh-my-moda/crates/oh-my-moda-cli/Cargo.toml: 新增 unicode-width = { workspace = true } 依賴，main.rs 使用 `use unicode_width::UnicodeWidthStr;` 但 CLI crate 未宣告此依賴，導致 CI cargo build 失敗

驗收條件:
- 解決 PR #30 與 main 的衝突（已透過 git merge main 解決並 commit）
- 修正 review agent 失敗，確保 prompt 函式正確處理 session name
- welcome screen 正確顯示當前目錄和模型名稱
- 基本的 VS Code Insiders 模式功能可用
- 移除違規 .sh 腳本，新腳本改寫為 Python（scripts/py/），消除 merge-guard bash_lint FAIL
- 修正 CI cargo build 失敗：補上缺失的 unicode-width 依賴

**大量刪除：** 與 main 合併解決衝突，並將 .sh 腳本改寫為 Python、搬移歸檔過時文件，導致 crates/ 與 docs/ 淨刪超過 150 行（與 main 相比 diff --stat 共數百檔，刪除逾 1 萬行）。此為本任務所需之衝突解決與清理，並非蓋掉主幹既有程式碼。
