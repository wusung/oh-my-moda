**Task ID:** RELEASE-v0.8.0-rc.1-rel-swe-backport-sa-070
**From:** triage
**To:** rel-swe
**Assignee:** rel-swe（由 lead/push 規則分配 rel-swe-N，不佔功能 swe 名額）
**Background:** 出版 v0.8.0-rc.1（待正式線；基底 切點 main 710ece3，cut/v0.8.0，凍結線尚無 rc；分支 release/v0.8.0）失敗：revert SA-070（計畫排除）的 4f380dbf7 在 release/v0.8.0 衝突（backlog、多個 handoff/*.md，見 release-last-v0.8.0.log）。可由 backport 取代：backport-register.sh 4f380dbf7dc7 0.8.0，swe 在分支上 git revert -m 1 4f380dbf7dc7 解衝突後 --seal，供 release.sh 下一輪合併到 release/v0.8.0，打出 v0.8.0-rc.1。主執行檔未變動（0.7.0-rc.4）。本線任務：D-025 D-026 D-027 D-028 SA-008 SA-094 SA-095 SA-096 SA-097 SA-098 SA-099 SA-100 SA-101 SA-102 SA-103 SA-104 SA-105 SA-107 SA-110 SA-111 SA-113 SA-117 SA-118 SA-176 SA-271 SA-272 SA-273；revert：D-023 SA-070。
**Scope:** 只做讓本線恢復的最小修正（在 backport 分支 4f380dbf7dc7-backport-v0.8.0 上 git revert -m 1 4f380dbf7dc7 並解衝突）；不寫合併單、不合併 main；不改 `.github/`、`scripts/`；不得有 rustfmt 式整檔變動（非新增檔單檔 >300 行，merge-guard 擋）。
**Acceptance Criteria:**
- backport 分支 4f380dbf7dc7-backport-v0.8.0 已從切點 main 710ece3 建立，worktree /home/ubuntu/Workspace/oh-my-moda-wt/4f380dbf7dc7-backport-v0.8.0 存在
- git revert -m 1 4f380dbf7dc7 已在該 worktree 解衝突並 commit（訊息含 Task ID）
- 在 worktree 的 oh-my-moda/ 跑 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 通過
- lead 執行 `backport-register.sh --seal 4f380dbf7dc7-backport-v0.8.0`（--allow-sensitive 若涉及受保護路徑），BPREG 登記 head
- release.sh 下一輪合併此 backport 分支到 release/v0.8.0，打出 v0.8.0-rc.1 tag，deployed.json 版號前進
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda-wt/4f380dbf7dc7-backport-v0.8.0/oh-my-moda
**Steps:**
1. Read /home/ubuntu/.local/state/oh-my-moda/release/cut/v0.8.0.txt，確認切點 main 710ece3
2. Bash：`bash /home/ubuntu/Workspace/oh-my-moda/scripts/backport-register.sh 4f380dbf7dc7 0.8.0`（建分支與 worktree），貼真實輸出；`ls` 確認 worktree 存在
3. 在 /home/ubuntu/Workspace/oh-my-moda-wt/4f380dbf7dc7-backport-v0.8.0/oh-my-moda：`git revert -m 1 4f380dbf7dc7`，解衝突（backlog、handoff/*.md），`git add -- <自己的檔>`、`git commit -m "<TaskID>: ..."`
4. Bash：在 worktree 的 oh-my-moda/ 跑 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast`，貼最後的 test result 行，有失敗先修
5. 通知 lead 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/backport-register.sh --seal 4f380dbf7dc7-backport-v0.8.0`（--allow-sensitive 若涉及受保護路徑）
6. release.sh 下一輪合併此 backport 分支到 release/v0.8.0，打出 v0.8.0-rc.1 tag
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow）；不合併、不直接執行 gh、不 prompt platform；只修本任務的問題。

**封存註記：** v0.8.0-rc.1 已於 2026-12-19 18:19:06 透過 release.sh 出版 PASS（deployed.json 0.8.0-rc.1，ci_run 50474706182，tag v0.8.0-rc.1），本修正單不需要，歸檔至此（lead，2026-12-19）。
