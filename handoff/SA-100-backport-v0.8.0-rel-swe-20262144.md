**Task ID:** SA-100-backport-v0.8.0
**From:** rel-triage
**To:** rel-swe-20262144
**Assignee:** rel-swe-20262144
**Background:** 出版 v0.8.0-rc.16 失敗：SA-100（PR #536，merge commit 01285a914，修改 `crates/oh-my-moda-cli/src/commands/line_input.rs`、`crates/oh-my-moda-ui/src/stdin_gate.rs` 等）cherry-pick 到 release/v0.8.0（基底 v0.8.0-rc.15）發生內容衝突，導致 v0.8.0-rc.16 出版失敗。SA-100 擁有這些檔的改動，歸屬 SA-100。
**Scope：** 在 worktree `/home/ubuntu/Workspace/oh-my-moda-wt/SA-100-backport-v0.8.0`（基底 `v0.8.0-rc.15`，已由 `backport-register.sh SA-100 0.8.0` 建立分支 `SA-100-backport-v0.8.0`）上只做讓 cherry-pick 恢復的最小衝突解決：執行 `git cherry-pick -m 1 01285a914`（01285a914 是合併 commit，需指定 -m 1），解 `docs/notes/swe/SA-100.md`、`crates/oh-my-moda-agent/src/loop_.rs`、`crates/oh-my-moda-agent/src/slash_commands.rs`、`crates/oh-my-moda-agent/tests/sa203_redo_plan_toggle.rs`、`crates/oh-my-moda-cli/src/commands/default.rs`、`crates/oh-my-moda-cli/src/interactive.rs` 與其他衝突檔的衝突，commit。不寫合併單、不合併 main、不改 `.github/`、`scripts/`、不整檔格式化。
**Acceptance Criteria:** `git cherry-pick -m 1 01285a914` 完成並 commit（`git log -1` 顯示 cherry-pick 訊息）；worktree 內 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 皆 0 failure。
**Artifact Location:** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-100-backport-v0.8.0/oh-my-moda/`
**Steps:**
1. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-100-backport-v0.8.0 status --short` 確認 worktree 乾淨且於分支 `SA-100-backport-v0.8.0`（證據：worktree 清、分支正確）。
2. Bash：`cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-100-backport-v0.8.0/oh-my-moda && git cherry-pick -m 1 01285a914`；若出現衝突，Edit 解衝突檔的 `<<<<<<<`/`=======`/`>>>>>>>` 標記，`git add` 衝突檔，再 `git cherry-pick --continue`（證據：cherry-pick 完成並 commit，`git log -1 --format=%h %s`）。
3. Bash：`cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-100-backport-v0.8.0/oh-my-moda && cargo check --workspace --tests 2>&1 | tail -5`（證據：`Finished` 且無 `error`）。
4. Bash：`cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-100-backport-v0.8.0/oh-my-moda && cargo test --workspace --no-fail-fast 2>&1 | grep -E '(test result: FAILED|^error|test failed)' || echo '0 failures'`（證據：所有測試組 0 failed）。
5. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-100-backport-v0.8.0 log --oneline -3`（證據：cherry-pick commit 在分支頂端）。
**Notes:** 完成後 rel-triage 執行 `backport-register.sh --seal SA-100-backport-v0.8.0`；同一修正再從 main 開 `RELEASE-v0.8.0-sa100-cherrypick`、`git cherry-pick -x` backport commit，走一般批次 forward-merge 到 main。不要載入任何 skill（例外：專案 skill oh-my-moda-workflow）；不要 prompt 自己；所有指令必須用 Bash tool 實際執行並貼真實輸出。
