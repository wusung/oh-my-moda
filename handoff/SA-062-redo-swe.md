**Task ID:** SA-062-redo-swe
**From:** lead（Done audit 2026-12-12 裁決）
**To:** swe-N
**Assignee:** swe-N
**Background:** Done audit 2026-12-12 判定 SA-062 改回 In Progress：驗收 FAIL（#1、#2、#3、#4、#6 實作缺陷），見 docs/acceptance/SA-062.md；實作寫在未編譯的 oh-my-moda/main.rs，等於未實作；需在 crates/oh-my-moda-cli/src/main.rs 重做。PR #43 merge-guard FAIL（crates/ 淨刪除 1049 行），多次合併衝突於 plugin.rs 與 main.rs。
**Scope:** 重做 SA-062（`claude agents`/`attach`/`logs`/`stop`/`rm`/`respawn` 子命令組，背景會話管理）：
1. 從 main 開新分支 SA-062-redo-swe-<NNN>
2. 在 crates/oh-my-moda-cli/src/main.rs 實作 REQ-062-background-session-commands.md（不寫在 oh-my-moda/main.rs）
3. 修復 plugin.rs 與 main.rs 的合併衝突
4. 確保不觸發 merge-guard（crates/ 淨刪除超標需在合併單寫「**大量刪除：** <理由>」）
5. cargo check --workspace 通過
6. 以 task_pr.py open SA-062 重推 PR
**Acceptance Criteria:**
- 合併衝突全部解決
- merge-guard 通過（crates/ 行數變化在 baseline 內或合併單註明大量刪除）
- cargo check --workspace exit 0
- PR 能合入 main
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-062-redo-swe-<NNN>/oh-my-moda
**Steps:**
1. Read handoff/SA-062-verify-fail.md 了解歷史失敗原因
2. Read docs/acceptance/SA-062.md 了解驗收條件
3. Read REQ-062-background-session-commands.md 了解需求
4. Bash：建立 worktree 於 /home/ubuntu/Workspace/oh-my-moda-wt/，分支 SA-062-redo-swe-<NNN>
5. 實作並修復，cargo check --workspace
6. git add、commit、以 task_pr.py open SA-062 開 PR
7. 貼 PR 編號與 head hash 給 lead
**Notes:** 不要修改其他任務的程式碼；只修 SA-062 相關；cargo-gate 阻止本機 cargo test，以 CI 判定為準。
