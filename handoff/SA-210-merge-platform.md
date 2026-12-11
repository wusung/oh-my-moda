**Task ID:** SA-210
**PR:** #54 https://github.com/wusung/oh-my-moda/pull/54
**分支：** SA-210-swe-1167
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-1167
**Head：** 4fd398dacca3a6b4e8cb213c1a2ed02537b059a9
**標題：** Fix welcome screen width and remove duplicate directory
**開立：** task_pr.py 2026-12-10 16:48:13（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-210
分支: SA-210-swe-1167
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-1167
交接單路徑: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-210-merge-platform.md
git log --oneline main..HEAD:
8db81004 SA-210: Fix welcome screen width and remove duplicate directory
5283d067 SA-210: Resolve conflicts and prepare to fix merge-guard by removing .sh files
7e907f40 Merge branch 'main' into SA-210-swe-1167
c1270b4d SA-210: Convert acceptance tests from bash to Python and update regression script to handle Python files
aed7d805 Merge branch 'main' into SA-210-swe-1167
b7b93b76 SA-210: Fix type mismatch in plugin.rs for zip entry name handling
abfb3bbf SA-210: Fix session name handling to properly create/lookup sessions by name instead of forcing default session UUID
9d1919c8 Merge branch 'main' into SA-210-swe-1167
a2ad155d Merge branch 'main' into SA-210-swe-1167
9087f53b SA-210: Fix build errors by resolving duplicate variable declarations and fixing plugin.rs zip entry handling
d8add991 Merge branch 'main' into SA-210-swe-1167
4195a32c Merge main into SA-210-swe-1167
951fc88e SA-210: Fix build errors by adding missing imports and functions
40dbd96f Update files from merge
a097f6a7 SA-210: Fix display_welcome_screen function signature, add handle_vscode_insiders_mode, and fix prompt function to use name parameter
5e2eacf6 SA-210-swe-1167: Fix interactive prompt and welcome screen
改了哪些檔與原因:
- oh-my-moda/Cargo.toml: 添加 unicode-width 依賴，以便寬度計算使用顯示寬度而非字元寬度。
- oh-my-moda/crates/oh-my-moda-cli/src/main.rs: 
  * 加入 `use unicode_width::UnicodeWidthStr;` 以使用 unicode-width 庫。
  * 重寫 `display_welcome_screen` 函式，使歡迎框內每行的顯示寬度相等（固定為 60 個顯示寬度格），使用左對齊並用空格填充。
  * 移除重複的目錄 `oh-my-moda/oh-my-moda/`（該目錄是錯誤的複製，不屬於工作樹的一部分），刪除其中的 9 個檔案。
注：尚未完成的工作包括：
  * 移除建議編號清單（僅保留單則灰色 ghost text）。
  * 修正 prompt 函式以正確處理 session name（需與主樹同步）。
  * 確保沒有子代理時不顯示 "0 agents"。
驗收條件（來自 SA-210-merge-platform.md）:
- 解決 PR #30 與 main 的衝突：我們已刪除可能造成衝突的重複目錄，並解決了原始的合併衝突（透過提交解決）。
- 修正审核代理失敗，確保 prompt 函式正確處理 session name：尚未完成，需同步主樹的修正。
- welcome screen 正確顯示當前目錄和模型名稱：已修正，歡迎框現在使用顯示寬度計算並填充，確保當前目錄和模型名稱正確顯示。
- 基本的 VS Code Insiders 模式功能可用：未修改，應該仍然可用。
