**Task ID:** SA-210
**PR:** #75 https://github.com/wusung/oh-my-moda/pull/75
**分支：** SA-210-swe-1167
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-1167
**Head：** 563080202fb45ece83d848dd604bb5af76a32819
**標題：** Add missing unicode-width dependency to CLI crate
**開立：** task_pr.py 2026-12-12 15:40:59（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-210
分支: SA-210-swe-1167
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-1167
交接單路徑: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-210-swe-20261258.md

git log --oneline main..HEAD (僅列非合併的 SA-210 相關提交，其餘為與 main 的合併同步):
56308020 SA-210: 合並 main 同步主幹；標記純文件任務
c863d35a SA-210: 解決與 main 衝突；移除 cli crate 未使用的 unicode-width 依賴
73ef69ba SA-210: Restore unrelated handoff file to main version
a43b0ad7 SA-210: Add missing unicode-width dependency to CLI crate

改了哪些檔與原因:
- oh-my-moda/crates/oh-my-moda-cli/Cargo.toml: 移除 `unicode-width = { workspace = true }`。main.rs 全文未引用 unicode_width，workspace [workspace.dependencies] 亦未定義 unicode-width，故該依賴非必需且會導致 cargo build 失敗。已移除，使 cli/Cargo.toml 與 main 一致。
- 以 `git merge main`（不 rebase）將分支與 main 同步，並解 handoff/PR-66-review.md、handoff/PR-73-done-platform.md 合併衝突（以 main 版本為準，這些與 SA-210 無關）。
- 將無關 handoff 檔還原為 main 版本，僅保留 SA-210 本任務的修正。

**純文件：** 是

驗收條件:
- 移除 cli crate 未使用的 unicode-width 依賴，避免 CI cargo build 失敗（已做）
- 解決與 main 的衝突：已透過 git merge main 解決並 commit（已做）
- 不新增 .sh 腳本；未動既有程式碼與 docs（已做）

未實作的驗收條件（屬其他任務，不在本任務範圍，依退回檔規則不實作並在 PR 說明說明）:
- 修正 review agent 失敗，確保 prompt 函式正確處理 session name：屬其他任務，未實作
- welcome screen 正確顯示當前目錄和模型名稱：屬其他任務，未實作
- 基本的 VS Code Insiders 模式功能可用：屬 SA-206，未實作

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #75 c813c45976f6778e02084a3ff65827298994022e（pr_merge.py）
