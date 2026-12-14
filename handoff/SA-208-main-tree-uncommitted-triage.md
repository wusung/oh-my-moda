**Task ID:** SA-208-main-tree-uncommitted
**From:** triage
**To:** SA-208 swe
**Assignee:** SA-208 swe
**Background:** 主 working tree 有未提交的程式碼改動：oh-my-moda/crates/oh-my-moda-cli/tests/boot3_hooks.rs。依 skill reference/lifecycle.md 原 Git Worktree §1，swe 必須在自己的 worktree 工作，不得在主 tree 留下未提交的程式碼。改動已從主 tree 還原，並搬移至 SA-208 worktree，備份儲存在 handoff/backup/SA-208-swe-ommd/。
**Scope:** SA-208 worktree 中的 boot3_hooks.rs 已包含此改動；swe 需在 SA-208 worktree 開 task PR 合併此改動；主 tree 不得再出現此檔的未提交改動。
**Acceptance Criteria:**
- 主 tree `git status --short -- oh-my-moda/crates/oh-my-moda-cli/tests/boot3_hooks.rs` 為空（無未提交改動）
- SA-208 worktree `git diff --stat -- oh-my-moda/crates/oh-my-moda-cli/tests/boot3_hooks.rs` 顯示此改動
- SA-208 執行 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-208` 開 task PR（推分支、開 PR、寫 PR 紀錄；不手寫合併單、不直接執行 gh）
- Review 通過後 platform pr-merge.sh 合併，pr-land.sh 同步 main
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-208-main-tree-uncommitted-triage.md
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/handoff/backup/SA-208-swe-ommd/boot3_hooks.rs.diff 確認備份內容
2. 在 SA-208 worktree `/home/ubuntu/Workspace/oh-my-moda-wt/SA-208-swe-ommd/oh-my-moda` 確認 boot3_hooks.rs 已有此改動（git diff --stat）
3. 執行 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-208` 開 task PR
4. 等待 review tab 審查通過，platform 執行 pr-merge.sh 合併
5. pr-land.sh 同步到 main
6. 確認主 tree `git status --short -- oh-my-moda/crates/oh-my-moda-cli/tests/boot3_hooks.rs` 為空
**Notes:** 不 fetch／pull／force。僅還原 boot3_hooks.rs 這一個檔，不碰其他角色的未提交改動（docs/bootstrap/ommd-watch.md、handoff/PR-*-review.md 等）。主 tree commit 只提交自己改的檔案（handoff.md §4.1 B.7），禁止 git add -A / git commit -a。

## Reply
**AGENTS.md:** hash=3cbf2f27603cae4259ab311e2f4ccb32238142563147b715ed016fc538237ead, 行數=45
**Decision:** 主 tree 有未提交的程式碼改動 oh-my-moda/crates/oh-my-moda-cli/tests/boot3_hooks.rs，違反 skill reference/lifecycle.md 原 Git Worktree §1（swe 必須在自己的 worktree 工作，不得在主 tree 留下未提交的程式碼）。已將此檔從主 tree 還原（git restore），改動已搬移至 SA-208 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-208-swe-ommd/oh-my-moda/oh-my-moda/crates/oh-my-moda-cli/tests/boot3_hooks.rs，備份儲存在 /home/ubuntu/Workspace/oh-my-moda/handoff/backup/SA-208-swe-ommd/boot3_hooks.rs.diff。SA-208 swe 需在自己的 worktree 開 task PR 合併此改動。
**派給誰:** SA-208 swe（開 task PR 合併 boot3_hooks.rs 改動）
**不需修:** 否（主 tree 不得留下未提交程式碼，必須修復並合併到 SA-208 worktree）
**交接單路徑:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-208-main-tree-uncommitted-triage.md
**預計驗證方式:** 
- 確認主 tree `git status --short -- oh-my-moda/crates/oh-my-moda-cli/tests/boot3_hooks.rs` 為空，
- 確認 SA-208 worktree `git diff --stat -- oh-my-moda/crates/oh-my-moda-cli/tests/boot3_hooks.rs` 顯示此改動，
- 確認 SA-208 執行 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-208` 開 task PR，
- 確認 review 通過後 platform pr-merge.sh 合併，pr-land.sh 同步 main，
