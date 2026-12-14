**Task ID:** MAIN-TREE-UNCOMMITTED-20261214-3
**From:** triage
**To:** lead
**Assignee:** lead
**Background:** 主 working tree 有未提交的程式碼改動：oh-my-moda/crates/oh-my-moda-agent/Cargo.toml、oh-my-moda/crates/oh-my-moda-agent/src/tool/exit_plan_mode.rs、oh-my-moda/crates/oh-my-moda-cli/Cargo.toml、oh-my-moda/crates/oh-my-moda-cli/src/main.rs。改動涉及移除 chrono 與 daemonize crate 依賴，改用 std::time 與 libc 自行實作。依 skill reference/lifecycle.md 原 Git Worktree §1，swe 必須在自己的 worktree 工作，不得在主 tree 留下未提交的程式碼。改動已從主 tree 還原，備份儲存在 handoff/backup/MAIN-TREE-UNCOMMITTED-20261214-3/main-tree-changes.diff。不得在主 tree commit 這些改動（git-guard 擋；2026-12-14 9fdbd920 被直接 commit 推上 main 致 CI 紅燈），程式碼只經 task PR 合入。
**Scope:** 需找出哪個 swe 的 pane cwd 在主 tree nested oh-my-moda/（herdr pane list 顯示 wD:p18 SA-208、wD:pW REQ-245/246/247、wD:pT Claude Code、wD:pF8 TRIAGE-procedure develop 測試失敗、wD:pZ Claude Code 等 cwd 在 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda），將此四檔改動搬回該 swe 的 worktree，然後該 swe 開 task PR 合併。
**Acceptance Criteria:**
- 主 tree `git status --short -- oh-my-moda/crates/oh-my-moda-agent/Cargo.toml oh-my-moda/crates/oh-my-moda-agent/src/tool/exit_plan_mode.rs oh-my-moda/crates/oh-my-moda-cli/Cargo.toml oh-my-moda/crates/oh-my-moda-cli/src/main.rs` 為空（已驗證）
- 備份檔 handoff/backup/MAIN-TREE-UNCOMMITTED-20261214-3/main-tree-changes.diff 存在（已驗證）
- 四檔改動已搬回對應 swe worktree
- 對應 swe 執行 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open <TaskID>` 開 task PR
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-TREE-UNCOMMITTED-20261214-3-triage.md
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/handoff/backup/MAIN-TREE-UNCOMMITTED-20261214-3/main-tree-changes.diff 確認備份內容
2. 依 herdr pane list cwd 判定哪個 swe 的 pane 在主 tree nested oh-my-moda/ 工作
3. 將四檔改動搬回該 swe 的 worktree（/home/ubuntu/Workspace/oh-my-moda-wt/<swe>/oh-my-moda/）
4. 該 swe 執行 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open <TaskID>` 開 task PR（推分支、開 PR、寫 PR 紀錄；不手寫合併單、不直接執行 gh）
5. 等待 review tab 審查通過，platform 執行 pr-merge.sh 合併
6. pr-land.sh 同步到 main
7. 確認主 tree 四檔 `git status --short` 為空
**Notes:** 不 fetch／pull／force。僅還原這四個檔，不碰其他角色的未提交改動（docs/bootstrap/ommd-watch.md、handoff/PR-*-review.md 等）。主 tree commit 只提交自己改的檔案（handoff.md §4.1 B.7），禁止 git add -A / git commit -a。
