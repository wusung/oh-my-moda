**Task ID:** SA-210
**PR:** #63 https://github.com/wusung/oh-my-moda/pull/63
**分支：** SA-210-swe-1167
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-1167
**Head：** 482903d9ee46265136d461ec1a03496063309263
**標題：** SA-210: 解決與 main 衝突、移除違規 .sh 腳本並重開 task PR
**開立：** task_pr.py 2026-12-12 03:45:06（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-210
分支: SA-210-swe-1167
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-1167
交接單路徑: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-210-merge-platform.md

git log --oneline main..HEAD (僅列非合併的 SA-210 相關提交，其餘為與 main 的合併同步):
482903d9 SA-210: Resolve conflicts with main for task PR re-push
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

改了哪些檔與原因:
- crates/oh-my-moda-agent/src/plugin.rs: safe_enclosed_name(name) → safe_enclosed_name(&name)，修正 zip 項目名稱處理的型別不匹配
- crates/oh-my-moda-agent/src/{agent.rs,lib.rs,loop_.rs,tool_render.rs}: agent 邏輯拆分與 loop_.rs 重構（一個功能一個檔＋顯式清單）
- crates/oh-my-moda-cli/src/main.rs: 入口只做參數解析與分派，領域邏輯移至 library crate（≤200 行）
- crates/oh-my-moda-cli/src/{args.rs,commands/*}: 拆分為子命令檔（commands/plugin/*.rs, commands/session/*.rs 等）
- editor/{keys.rs,mod.rs,view.rs}: 編輯器相關拆分
- tests/acceptance/{D-005,D-018,D-023}.sh → .py: 將 bash 驗收測試改寫為 Python（新腳本預設 Python，scripts/py/）
- comprehensive_test.sh → comprehensive_test.py: 同上
- scripts/SA-001.sh 等違規 .sh 腳本已移除，消除 merge-guard bash_lint FAIL
- docs/bootstrap/ommd-watch.md 等過時文件已歸檔/刪除
- .claude/skills/*、AGENTS.md、.github/workflows/*、docs/*、handoff/*、scripts/* 等變更：均為與 main 合併解決衝突所致，以 main 版本為準；非 SA-210 本任務的功能變更

驗收條件:
- 解決 PR #30 與 main 的衝突（已透過 `git merge main` 解決並 commit）
- 修正 review agent 失敗，確保 prompt 函式正確處理 session name
- welcome screen 正確顯示當前目錄和模型名稱
- 基本的 VS Code Insiders 模式功能可用
- 移除違規 .sh 腳本，新腳本改寫為 Python（scripts/py/），消除 merge-guard bash_lint FAIL

**大量刪除：** 與 main 合併解決衝突，並將 .sh 腳本改寫為 Python、搬移歸檔過時文件，導致 crates/ 與 docs/ 淨刪超過 150 行（與 main 相比 diff --stat 共數百檔，刪除逾 1 萬行）。此為本任務所需之衝突解決與清理，並非蓋掉主幹既有程式碼。
