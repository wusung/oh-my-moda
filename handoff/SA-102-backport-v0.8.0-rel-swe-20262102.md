**Task ID:** SA-102-backport-v0.8.0
**From:** rel-triage
**To:** rel-swe-20262102
**Assignee:** rel-swe-20262102
**Background:** 出版 v0.8.0-rc.16 失敗：SA-102（PR #524，merge commit 00d7bed74，修改 `crates/oh-my-moda-cli/src/commands/install.rs` 等）cherry-pick 到 release/v0.8.0（HEAD `ce675cd8a`，基底 v0.8.0-rc.15）發生內容衝突（`commands/install.rs` CONFLICT），`git cherry-pick --continue` 無法進行，導致 v0.8.0-rc.16 出版失敗。SA-102 擁有這些檔的改動，歸屬 SA-102。
**Scope：** 在 worktree `/home/ubuntu/Workspace/oh-my-moda-wt/SA-102-backport-v0.8.0`（基底 `v0.8.0-rc.15`，已由 `backport-register.sh SA-102 0.8.0` 建立分支 `SA-102-backport-v0.8.0`）上只做讓 cherry-pick 恢復的最小衝突解決：執行 `git cherry-pick 00d7bed74`，解 `crates/oh-my-moda-cli/src/commands/install.rs` 與其他衝突檔的衝突，commit。不寫合併單、不合併 main、不改 `.github/`、`scripts/`、不整檔格式化。
**Acceptance Criteria:** `git cherry-pick 00d7bed74` 完成並 commit（`git log -1` 顯示 cherry-pick 訊息）；worktree 內 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 皆 0 failure。
**Artifact Location:** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-102-backport-v0.8.0/oh-my-moda/`
**Steps:**
1. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-102-backport-v0.8.0 status --short` 確認 worktree 乾淨且於分支 `SA-102-backport-v0.8.0`（證據：worktree 清、分支正確）。
2. Bash：`cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-102-backport-v0.8.0/oh-my-moda && git cherry-pick 00d7bed74`；若出現衝突，Edit 解 `crates/oh-my-moda-cli/src/commands/install.rs` 等衝突檔的 `<<<<<<<`/`=======`/`>>>>>>>` 標記，`git add` 衝突檔，再 `git cherry-pick --continue`（證據：cherry-pick 完成並 commit，`git log -1 --format=%h %s`）。
3. Bash：`cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-102-backport-v0.8.0/oh-my-moda && cargo check --workspace --tests 2>&1 | tail -5`（證據：`Finished` 且無 `error`）。
4. Bash：`cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-102-backport-v0.8.0/oh-my-moda && cargo test --workspace --no-fail-fast 2>&1 | grep -E '(test result: FAILED|^error|test failed)' || echo '0 failures'`（證據：所有測試組 0 failed）。
5. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-102-backport-v0.8.0 log --oneline -3`（證據：cherry-pick commit 在分支頂端）。
**Notes:** 完成後 rel-triage 執行 `backport-register.sh --seal SA-102-backport-v0.8.0`；同一修正再從 main 開 `RELEASE-v0.8.0-sa102-cherrypick`、`git cherry-pick -x` backport commit，走一般批次 forward-merge 到 main。不要載入任何 skill（例外：專案 skill oh-my-moda-workflow）；不要 prompt 自己；所有指令必須用 Bash tool 實際執行並貼真實輸出。

## Reply

SA-102-backport-v0.8.0 已完成：
1. `git cherry-pick 00d7bed74` 完成並 commit（30b598163 Merge pull request #524 from wusung/SA-102-swe-20262043），`git log -1` 顯示 cherry-pick 訊息。
2. `cargo check --workspace --tests`：Finished，無 error。
3. `cargo test --workspace --no-fail-fast`：全部通過，0 failed。
4. rel-triage 已執行 `backport-register.sh --seal SA-102-backport-v0.8.0 --allow-sensitive`：BACKPORT OK SA-102-backport-v0.8.0 30b5981636b4。

