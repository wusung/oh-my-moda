**Task ID:** D-060-backport-v0.8.0
**From:** rel-triage
**To:** rel-swe-20262173
**Assignee:** rel-swe-20262173
**Background:** 出版 v0.8.0-rc.16 失敗：D-060（PR #514，合併 commit 904d24060）cherry-pick 到 release/v0.8.0（基底 v0.8.0-rc.15）發生多個檔案衝突（sa013_tool_allowlist.rs、sa039_forward_subagent_text.rs、sa060_ultrareview.rs、sa118_interrupt.rs、sa133_unchecked_action.rs、sa202.rs、sa221_auth_request_path.rs、session.rs、anthropic.rs 等），導致 release.sh 合併回 release/v0.8.0 時衝突，出版失敗。需要在 backport 分支 D-060-backport-v0.8.0 上執行 `git cherry-pick -m 1 904d24060` 並解決所有衝突，cargo test 0 failure，然後 seal。
**Scope:** 在 worktree `/home/ubuntu/Workspace/oh-my-moda-wt/D-060-backport-v0.8.0/oh-my-moda`（基底 `ce675cd8a`，分支 `D-060-backport-v0.8.0`）上只做讓 cherry-pick 恢復的最小衝突解決：
1. 執行 `git cherry-pick -m 1 904d24060`（合併 commit，需指定 -m 1）。
2. 解決所有衝突檔（sa013、sa039、sa060、sa118、sa133、sa202、sa221、session、anthropic 等），`git add` 後 `git cherry-pick --continue`。
3. 保留 D-060 的修正內容，不改 `.github/`、`scripts/`、不整檔格式化。
4. commit 後確保 worktree 乾淨。
**Acceptance Criteria:** `git log -1` 顯示 cherry-pick 完成並 commit；worktree 內 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 皆 0 failure；無衝突標記。
**Artifact Location:** `/home/ubuntu/Workspace/oh-my-moda-wt/D-060-backport-v0.8.0/oh-my-moda/`
**Steps:**
1. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-060-backport-v0.8.0/oh-my-moda status --short` 確認 worktree 乾淨且於分支 `D-060-backport-v0.8.0`。
2. Bash：`cd /home/ubuntu/Workspace/oh-my-moda-wt/D-060-backport-v0.8.0/oh-my-moda && git cherry-pick -m 1 904d24060`；若出現衝突，Edit 解衝突檔的 `<<<<<<<`/`=======`/`>>>>>>>` 標記，`git add` 衝突檔，再 `git cherry-pick --continue`（證據：cherry-pick 完成並 commit，`git log -1 --format=%h %s`）。
3. Bash：`cd /home/ubuntu/Workspace/oh-my-moda-wt/D-060-backport-v0.8.0/oh-my-moda && cargo check --workspace --tests 2>&1 | tail -5`（證據：`Finished` 且無 `error`）。
4. Bash：`cd /home/ubuntu/Workspace/oh-my-moda-wt/D-060-backport-v0.8.0/oh-my-moda && cargo test --workspace --no-fail-fast 2>&1 | grep -E '(test result: FAILED|^error|test failed)' || echo '0 failures'`（證據：所有測試組 0 failed）。
5. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-060-backport-v0.8.0/oh-my-moda log --oneline -3`（證據：cherry-pick commit 在分支頂端）。
6. 完成後回報 rel-triage，由 rel-triage 執行 `backport-register.sh --seal D-060-backport-v0.8.0`，再 forward-merge 到 main。
**Notes:** 完成後 rel-triage 執行 `--seal`；同一修正再從 main 開 `RELEASE-v0.8.0-d060-cherrypick`、`git cherry-pick -x` backport commit，走一般批次 forward-merge 到 main。不要載入任何 skill（例外：專案 skill oh-my-moda-workflow）；不要 prompt 自己；所有指令必須用 Bash tool 實際執行並貼真實輸出。
