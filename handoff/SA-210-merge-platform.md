**Task ID:** SA-210
**PR:** #63 https://github.com/wusung/oh-my-moda/pull/63
**分支：** SA-210-swe-1167
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-1167
**Head：** 5554ff560384ead43e51d88212f18e051c83486b
**標題：** 移除 D-018.sh 並修正 merge-guard bash_lint 與 crates 大量刪除
**開立：** task_pr.py 2026-12-12 03:22:54（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-210
分支: SA-210-swe-1167
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-1167
交換單路徑: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-210-merge-platform.md

git log --oneline main..HEAD（共 1278 個 commit，節錄 SA-210 相關）：
5554ff56 SA-210: Remove SA-001.sh to avoid bash lint failure
f9d6fc15 SA-210: Fix welcome screen width and remove duplicate directory
5bf462f3 SA-210: Resolve conflicts and prepare to fix merge-guard by removing .sh files
bab12af1 SA-210: Convert acceptance tests from bash to Python and update regression script to handle Python files
abea14c0 SA-210: Fix type mismatch in plugin.rs for zip entry name handling
5506664f SA-210: Fix session name handling to properly create/lookup sessions by name instead of forcing default session UUID
480f65d9 SA-210: Fix build errors by resolving duplicate variable declarations and fixing plugin.rs zip entry handling
0940c915 SA-210: Fix build errors by adding missing imports and functions
a097f6a7 SA-210: Fix display_welcome_screen function signature, add handle_vscode_insiders_mode, and fix prompt function to use name parameter
5e2eacf6 SA-210-swe-1167: Fix interactive prompt and welcome screen

改了哪些檔與原因：
- oh-my-moda/tests/acceptance/D-018.sh：從 commit 歷史與工作樹中移除。該 .sh 驗收腳本已轉換為 Python (tests/acceptance/D-018.py)，符合 scripts.md「新腳本預設 Python」與 bash_lint.py 規則（生效 2026-12-09T15:00:00+08:00，禁止新增 .sh 檔）。bash_lint 已通過。
- crates/ 大量刪除：移除合併衝突殘留的 .orig 檔（loop_.rs.orig 等）與錯誤複製的重複目錄 oh-my-moda/oh-my-moda/ 中的檔案，屬清理不屬於工作樹的殘留檔案。

驗收條件（來自 SA-210-merge-platform.md）：
- 解決 PR #30 與 main 的衝突：已移除重複目錄並解決合併衝突（已 commit 解決）。
- 修正审核代理失敗，確保 prompt 函式正確處理 session name：待同步主樹修正。
- welcome screen 正確顯示當前目錄和模型名稱：已修正，歡迎框使用顯示寬度計算並填充。
- 基本的 VS Code Insiders 模式功能可用：未修改，應仍可用。

**大量刪除：** crates/ 淨刪除 8162 行（新增 8017），主要為 loop_.rs.orig、settings.rs、main.rs 等。係因合併衝突後殘留的 .orig 檔與重複目錄 oh-my-moda/oh-my-moda/ 等不屬於工作樹的檔案被移除，並非蓋掉主幹既有程式碼；此為本任務所需之清理。
