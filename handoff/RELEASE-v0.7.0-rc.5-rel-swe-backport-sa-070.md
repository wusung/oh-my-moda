**Task ID:** RELEASE-v0.7.0-rc.5-rel-swe-backport-sa-070
**From:** triage
**To:** rel-swe
**Assignee:** rel-swe（由 lead/push 規則分配 rel-swe-N，不佔功能 swe 名額）
**Background:** 出版 v0.7.0-rc.5（待正式線；基底 v0.7.0-rc.4，切點 main 7605b1f，分支 release/v0.7.0）失敗：SA-070：cherry-pick 4f380dbf7 到 release/v0.7.0 衝突（需要 backport 分支 SA-070-backport-v0.7.0，從 v0.7.0-rc.4 開）。主執行檔未變動（0.7.0-rc.4）。release-last-v0.7.0.log：`Auto-merging oh-my-moda/docs/requirements/backlog.md CONFLICT (content)`、`error: could not apply 4f380dbf7... Merge pull request #161 from wusung/SA-070-backlog-exclude`。SA-070 已合入 main（PR #161 4f380dbf7），但 cherry-pick 到凍結線衝突。
**Scope:** 只做讓本線恢復的最小修正（在 backport 分支 SA-070-backport-v0.7.0 上 cherry-pick -x 4f380dbf7 並解衝突）；不寫合併單、不合併 main；不改 `.github/`、`scripts/`；不得有 rustfmt 式整檔變動（非新增檔單檔 >300 行，merge-guard 擋）。
**Acceptance Criteria:**
- backport 分支 SA-070-backport-v0.7.0 已從 v0.7.0-rc.4 建立，worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-070-backport-v0.7.0 存在
- `git cherry-pick -x 4f380dbf7` 已在該 worktree 解衝突並 commit（訊息含 Task ID）
- 在 worktree 的 oh-my-moda/ 跑 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 通過
- lead 執行 `backport-register.sh --seal SA-070-backport-v0.7.0`（--allow-sensitive 若涉及受保護路徑），BPREG 登記 head
- release.sh 下一輪合併此 backport 分支到 release/v0.7.0，打出 v0.7.0-rc.5 tag，deployed.json 版號前進
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-070-backport-v0.7.0/oh-my-moda
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/release-last-v0.7.0.log 尾部，確認衝突細節
2. Bash：`bash /home/ubuntu/Workspace/oh-my-moda/scripts/backport-register.sh SA-070 0.7.0`（從 v0.7.0-rc.4 建分支與 worktree），貼真實輸出；`ls` 確認 worktree 存在
3. 在 /home/ubuntu/Workspace/oh-my-moda-wt/SA-070-backport-v0.7.0/oh-my-moda：`git cherry-pick -x 4f380dbf7`，解衝突（backlog.md），`git add -- <自己的檔>`、`git commit -m "<TaskID>: ..."`
4. Bash：在 worktree 的 oh-my-moda/ 跑 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast`，貼最後的 test result 行，有失敗先修
5. 通知 lead 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/backport-register.sh --seal SA-070-backport-v0.7.0`（--allow-sensitive 若涉及受保護路徑）
6. release.sh 下一輪合併此 backport 分支到 release/v0.7.0，打出 v0.7.0-rc.5 tag
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow）；不合併、不直接執行 gh、不 prompt platform；只修本任務的問題。
