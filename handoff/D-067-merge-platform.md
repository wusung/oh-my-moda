**Task ID:** D-067
**PR:** #572 https://github.com/wusung/oh-my-moda/pull/572
**分支：** D-067-swe-20262143
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-067-swe-20262143
**Head：** 59fcdb30772070c77f1ba13cdf5d4043a55a1838
**標題：** D-067: default/acceptEdits ReadOnly 僅在工作目錄內放行，範圍外回 Prompt
**開立：** task_pr.py 2026-12-21 14:48:32（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: D-067
分支: D-067-swe-20262143
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-067-swe-20262143/oh-my-moda
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/D-067-swe-20262143.md

git log --oneline main..HEAD:
59fcdb307 D-067: default/acceptEdits ReadOnly 僅在工作目錄內放行，範圍外回 Prompt

改了哪些檔與原因：
- crates/oh-my-moda-config/src/permission.rs：新增 ToolClass::ReadOnlyOutsideWorkingDirs；classify_tool 將 read/glob/grep 目標在 cwd／--add-dir／permissions.additionalDirectories 外時歸此類；decide 在 Manual/Plan 對此類回 Prompt（CC parity）；AcceptEdits 轉交 scope::accept_edits_decision；Auto 維持 cwd 外唯讀放行（REQ-289 OQ-5，不受影響）。
- crates/oh-my-moda-config/src/permission/scope.rs：accept_edits_decision 增加 ReadOnlyOutsideWorkingDirs 分支，回 Prompt（CC 文案）。
- crates/oh-my-moda-config/src/permission/scope/tests.rs：新增 read/glob 範圍內外、acceptEdits 行為測試。
- crates/oh-my-moda-config/src/permission/tests.rs：新增 decide_readonly_outside_working_dirs_matrix 矩陣測試（Manual/AcceptEdits/Plan Prompt、Auto Allow、cwd 內仍 Allow）。
- crates/oh-my-moda-cli/src/args/help.rs：PERMISSIONS 段同步改寫讀取邊界語義（D-067）。
- block.rs：未動，已透過 scope::within_working_directories → block::working_directories 與 permission 共用同一路徑判斷函式，blockReads / blockWrites 一併受益。

驗收條件：
- default（manual）與 acceptEdits 下 ReadOnly（read／glob／grep）只在 cwd／--add-dir／permissions.additionalDirectories 內自動放行，範圍外回 Prompt；plan 模式同理（REQ-153）。
- auto 維持 cwd 外唯讀放行（REQ-289 OQ-5）。
- --help PERMISSIONS 段同步改寫。
- 補測試：cwd 內外 ReadOnly、add-dir 內放行、deny 規則命中仍擋。
- cargo check --workspace --tests 與 cargo test -p oh-my-moda-config --no-fail-fast 通過（348 passed, 0 failed；新增 D-067 測試皆通過）。
- commit 訊息含 D-067；以 task_pr.py open D-067 開 task PR（推分支、寫 PR 紀錄 handoff/D-067-merge-platform.md；不直接執行 gh）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
