**Task ID:** SA-210
**PR:** #75 https://github.com/wusung/oh-my-moda/pull/75
**分支：** SA-210-swe-1167
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-1167
**Head：** 73ef69ba14d2231e13b31ce7d5e07ed7c19000ab
**標題：** Add missing unicode-width dependency to CLI crate
**開立：** task_pr.py 2026-12-12 12:05:27（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-210
分支: SA-210-swe-1167
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-1167
交接單路徑: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-210-swe-20261254.md

git log --oneline main..HEAD (僅列非合併的 SA-210 相關提交，其餘為與 main 的合併同步):
a43b0ad7 SA-210: Add missing unicode-width dependency to CLI crate
73ef69ba SA-210: Restore unrelated handoff file to main version

改了哪些檔與原因:
- oh-my-moda/crates/oh-my-moda-cli/Cargo.toml: 新增 `unicode-width = { workspace = true }` 依賴。main.rs 使用 `use unicode_width::UnicodeWidthStr;` 但 CLI crate 未宣告此依賴，導致 CI cargo build 失敗。僅保留此一行核心改動。

已將 main.rs 還回 main 的模組化版本（256 行），移除 SA-210 branch 既有的 crates/ 大幅刪除（loop_.rs、agent.rs、lib.rs、cli_session_store.rs、tool_render.rs、render.rs 等）、docs/ 異動與 handoff/ 異動，使 PR diff 僅剩 SA-210 的核心依賴補齊。

驗收條件:
- 修正 CI cargo build 失敗：補上缺失的 unicode-width 依賴（已做）
- 解決 PR #30 與 main 的衝突：已透過 git merge main 解決並 commit（已做）
- 移除違規 .sh 腳本：SA-210 branch 既有的 .sh 改動已全部還原，僅保留 Cargo.toml 依賴改動；本任務不新增 .sh 腳本（已做）

未實作的驗收條件（屬其他任務，不在本任務範圍，依退回檔規則不實作並在 PR 說明說明）:
- 修正 review agent 失敗，確保 prompt 函式正確處理 session name：屬其他任務，未實作
- welcome screen 正確顯示當前目錄和模型名稱：屬其他任務，未實作
- 基本的 VS Code Insiders 模式功能可用：屬 SA-206，未實作

🤖 Generated with [Claude Code](https://claude.com/claude-code)
