**Task ID:** MAIN-TREE-UNCOMMITTED-20261215-10
**From:** triage
**To:** lead
**Assignee:** lead
**Background:** 主 working tree 有未提交的程式碼改動：oh-my-moda/crates/oh-my-moda-agent/Cargo.toml、oh-my-moda/crates/oh-my-moda-agent/src/tool/exit_plan_mode.rs、oh-my-moda/crates/oh-my-moda-cli/Cargo.toml、oh-my-moda/crates/oh-my-moda-cli/src/main.rs。改動涉及移除 chrono 與 daemonize crate 依賴，改用 std::time 與 libc 自行實作。依 skill reference/lifecycle.md 原 Git Worktree §1，swe 必須在自己的 worktree 工作，不得在主 tree 留下未提交的程式碼。改動已從主 tree 還原，備份儲存在 handoff/backup/MAIN-TREE-UNCOMMITTED-20261215-10/main-tree-changes.diff。不得在主 tree commit 這些改動（git-guard 擋；2026-12-14 9fdbd920 被直接 commit 推上 main 致 CI 紅燈），程式碼只經 task PR 合入。
**Scope:** 需找出哪個 swe 的 pane cwd 在主 tree nested oh-my-moda/（herdr pane list 顯示 wD:p18 SA-208、wD:pW REQ-245/246/247、wD:pT Claude Code、wD:pF8 TRIAGE-procedure develop 測試失敗、wD:pZ Claude Code 等 cwd 在 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda），將此四檔改動搬回該 swe 的 worktree，然後該 swe 開 task PR 合併。
**Acceptance Criteria:**
- 主 tree `git status --short -- oh-my-moda/crates/oh-my-moda-agent/Cargo.toml oh-my-moda/crates/oh-my-moda-agent/src/tool/exit_plan_mode.rs oh-my-moda/crates/oh-my-moda-cli/Cargo.toml oh-my-moda/crates/oh-my-moda-cli/src/main.rs` 為空（已驗證）
- 備份檔 handoff/backup/MAIN-TREE-UNCOMMITTED-20261215-10/main-tree-changes.diff 存在（已驗證）
- 四檔改動已搬回對應 swe worktree
- 對應 swe 執行 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open <TaskID>` 開 task PR
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-TREE-UNCOMMITTED-20261215-10-triage.md
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/handoff/backup/MAIN-TREE-UNCOMMITTED-20261215-10/main-tree-changes.diff 確認備份內容
2. 依 herdr pane list cwd 判定哪個 swe 的 pane 在主 tree nested oh-my-moda/ 工作
3. 將四檔改動搬回該 swe 的 worktree（/home/ubuntu/Workspace/oh-my-moda-wt/<swe>/oh-my-moda/）
4. 該 swe 執行 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open <TaskID>` 開 task PR（推分支、開 PR、寫 PR 紀錄；不手寫合併單、不直接執行 gh）
5. 等待 review tab 審查通過，platform 執行 pr-merge.sh 合併
6. pr-land.sh 同步到 main
7. 確認主 tree 四檔 `git status --short` 為空
**Notes:** 不 fetch／pull／force。僅還原這四個檔，不碰其他角色的未提交改動（docs/bootstrap/ommd-watch.md、handoff/PR-*-review.md 等）。主 tree commit 只提交自己改的檔案（handoff.md §4.1 B.7），禁止 git add -A / git commit -a。

## Reply
**AGENTS.md:** hash=3cbf2f27603cae4259ab311e2f4ccb32238142563147b715ed016fc538237ead, 行數=45
**Decision:** 主 tree 有 4 個未提交程式碼檔（oh-my-moda/crates/oh-my-moda-agent/Cargo.toml、oh-my-moda/crates/oh-my-moda-agent/src/tool/exit_plan_mode.rs、oh-my-moda/crates/oh-my-moda-cli/Cargo.toml、oh-my-moda/crates/oh-my-moda-cli/src/main.rs），違反 skill reference/lifecycle.md 原 Git Worktree §1。已將這 4 個檔從主 tree 還原（git restore），diff 備份於 /home/ubuntu/Workspace/oh-my-moda/handoff/backup/MAIN-TREE-UNCOMMITTED-20261215-10/main-tree-changes.diff（197 行）。herdr pane list 顯示 5 個 pane cwd 在主 tree nested oh-my-moda/：wD:p18 (SA-208 oh-my-moda worktree, done)、wD:pW (REQ-245/246/247 提交與差距分析, idle)、wD:pT (Claude Code, working)、wD:pF8 (TRIAGE-procedure develop 測試失敗, working)、wD:pZ (Claude Code, working)。需由 lead 指派哪個 swe 擁有此改動，並將 diff 搬回該 swe worktree，由該 swe 開 task PR 合併。
**派給誰:** lead（指派具體 swe；由該 swe 在自己的 worktree 開 task PR 合併 4 檔改動）
**不需修:** 否（主 tree 不得留下未提交程式碼，必須修復並搬回對應 swe worktree）
**交接單路徑:** /home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-TREE-UNCOMMITTED-20261215-10-triage.md
**預計驗證方式:** 
- 確認主 tree 4 檔 `git status --short` 為空，
- 確認備份檔 handoff/backup/MAIN-TREE-UNCOMMITTED-20261215-10/main-tree-changes.diff 存在，
- 確認 4 檔改動已搬回對應 swe worktree（git diff --stat 顯示此改動），
- 確認該 swe 執行 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open <TaskID>` 開 task PR，
- 確認 review 通過後 platform pr-merge.sh 合併，pr-land.sh 同步 main，
