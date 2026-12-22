**Task ID:** SA-258-backport-v0.8.0
**From:** rel-triage
**To:** rel-swe-20262199
**Assignee:** rel-swe-20262199
**Background:** 出版 v0.8.0-rc.16 失敗：SA-258（PR #565，合併 commit 34538a7）cherry-pick 到 release/v0.8.0（基底 v0.8.0-rc.15）發生多個檔案衝突（oh-my-moda/crates/oh-my-moda-cli/src/commands/auth/login.rs、oh-my-moda/crates/oh-my-moda-config/src/settings.rs、scripts/module-baseline.json 等），導致 release.sh 合併回 release/v0.8.0 時衝突，出版失敗。需要在 backport 分支 SA-258-backport-v0.8.0 上執行 `git cherry-pick -m 1 34538a7` 並解決所有衝突，cargo test 0 failure，然後 seal。
**Scope:** 在 worktree `/home/ubuntu/Workspace/oh-my-moda-wt/SA-258-backport-v0.8.0/oh-my-moda`（基底 `v0.8.0-rc.15`，分支 `SA-258-backport-v0.8.0`）上只做讓 cherry-pick 恢復的最小衝突解決：
1. 執行 `git cherry-pick -m 1 34538a7`（合併 commit，需指定 -m 1）。
2. 解決所有衝突檔（login.rs、settings.rs、scripts/module-baseline.json 等），`git add` 後 `git cherry-pick --continue`。
3. 衝突逐段合併，不可整檔取單邊：保留本線（v0.8.0-rc.15）既有行為，只加入 SA-258 的改動；SA-258 依賴但本線沒有的 main 功能不要帶入，改為配合本線的 API。不改 `.github/`；`scripts/` 只准改 `scripts/module-baseline.json`（數值以合併後實測，不得高於本線原值；做不到就回報 rel-triage）；不整檔格式化。
4. commit 後確保 worktree 乾淨。
**Acceptance Criteria:** `git log -1` 顯示 cherry-pick 完成並 commit；worktree 內 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 皆 0 failure；無衝突標記。
**Artifact Location:** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-258-backport-v0.8.0/oh-my-moda/`
**Steps:**
1. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-258-backport-v0.8.0/oh-my-moda status --short` 確認 worktree 乾淨且於分支 `SA-258-backport-v0.8.0`。
2. Bash：`cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-258-backport-v0.8.0/oh-my-moda && git cherry-pick -m 1 34538a7`；若出現衝突，Edit 解衝突檔的 `<<<<<<<`/`=======`/`>>>>>>>` 標記，`git add` 衝突檔，再 `git cherry-pick --continue`（證據：cherry-pick 完成並 commit，`git log -1 --format=%h %s`）。
3. Bash：`cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-258-backport-v0.8.0/oh-my-moda && cargo check --workspace --tests 2>&1 | tail -5`（證據：`Finished` 且無 `error`）。
4. Bash：`cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-258-backport-v0.8.0/oh-my-moda && cargo test --workspace --no-fail-fast 2>&1 | grep -E '(test result: FAILED|^error|test failed)' || echo '0 failures'`（證據：所有測試組 0 failed）。
5. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-258-backport-v0.8.0/oh-my-moda log --oneline -3`（證據：cherry-pick commit 在分支頂端）。
6. 完成後回報 rel-triage，由 rel-triage 執行 `backport-register.sh --seal SA-258-backport-v0.8.0`（如涉及 scripts/ 改動需 --allow-sensitive），再 forward-merge 到 main。
**Notes:** 完成後 rel-triage 執行 `--seal`；同一修正再從 main 開 `RELEASE-v0.8.0-sa258-cherrypick`、`git cherry-pick -x` backport commit，走一般批次 forward-merge 到 main。不要載入任何 skill（例外：專案 skill oh-my-moda-workflow）；不要 prompt 自己；所有指令必須用 Bash tool 實際執行並貼真實輸出。
