**Task ID:** SA-043-backport-v0.10.0
**From:** rel-triage
**To:** rel-swe-20262169
**Assignee:** rel-swe-20262169
**Background:** 出版 v0.10.0-rc.1 失敗（run 50867248347，commit 1454b5cab）：build-test 編譯成功並跑到 1928 項測試，但 7 項 `oh-my-moda-cli::sa043_permission_prompts`（ac043_02／03／04／05×2／06／08）失敗，另有 lint 與 scripts-e2e FAIL。release/v0.10.0 與 main 在 `crates/oh-my-moda-config/src/permission.rs`、`scope.rs`、`scope/tests.rs` 及 cli crate 有差異，需調查 sa043 失敗是否與 main 同源、是否在本線範圍，並修正讓 release/v0.10.0 能出版 rc。
**Scope:** 在 worktree `/home/ubuntu/Workspace/oh-my-moda-wt/SA-043-backport-v0.10.0/oh-my-moda`（基底 `ed8119957`，分支 `SA-043-backport-v0.10.0`）上只做讓 release/v0.10.0 恢復的最小修正：
1. 閱讀 `crates/oh-my-moda-cli/tests/sa043_permission_prompts.rs` 與 `crates/oh-my-moda-config/src/permission_prompts.rs`、`permission.rs`，理解 sa043 測試預期行為。
2. 比較 main 與 release/v0.10.0 在 permission.rs/scope.rs 的差異（main 沒有 `ReadOnlyOutsideWorkingDirs` 移除等變更），判斷 sa043 失敗是否為 release/v0.10.0 特有回歅。
3. 只做讓 sa043 測試通過的最小修正（不改 `.github/`、`scripts/`、不整檔格式化），commit。
**Acceptance Criteria:** `cargo check --workspace --tests` 0 error；`cargo test --test sa043_permission_prompts --no-fail-fast` 0 failure；worktree 乾淨。
**Artifact Location:** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-043-backport-v0.10.0/oh-my-moda/`
**Steps:**
1. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-043-backport-v0.10.0/oh-my-moda status --short` 確認 worktree 乾淨且於分支 `SA-043-backport-v0.10.0`。
2. Bash：`cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-043-backport-v0.10.0/oh-my-moda && cargo check --workspace --tests 2>&1 | tail -5`（證據：`Finished` 且無 `error`）。
3. Bash：`cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-043-backport-v0.10.0/oh-my-moda && cargo test --test sa043_permission_prompts --no-fail-fast 2>&1 | grep -E '(test result: FAILED|^error|test failed)' || echo '0 failures'`（證據：sa043 測試 0 failed）。
4. 若發現 sa043 失敗與 main 同源（非回歅），回報 rel-triage，由 rel-triage 請 rel-pm 排除肇事任務；若為 release/v0.10.0 特有回歅，修正並 commit。
5. 完成後回報 rel-triage，由 rel-triage 執行 `backport-register.sh --seal SA-043-backport-v0.10.0`，再 forward-merge 到 main。
**Notes:** 完成後 rel-triage 執行 `--seal`；同一修正再從 main 開 `RELEASE-v0.10.0-sa043-cherrypick`、`git cherry-pick -x` backport commit，走一般批次 forward-merge 到 main。不要載入任何 skill（例外：專案 skill oh-my-moda-workflow）；不要 prompt 自己；所有指令必須用 Bash tool 實際執行並貼真實輸出。
**Reply:** 重派：rel-swe-20262169 結案為誤判（worktree 0 commit 代表「未動工」而非「無需修正」，SA-043-backport-v0.10.0 為 v0.10.0 出版阻斷，必須實際修 sa043 失敗後才能發布 rc）。重新派給新 rel-swe-20262174（tab rel-swe-20262174，pane wD:p2MQ 複用原 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-043-backport-v0.10.0/oh-my-moda，分支 SA-043-backport-v0.10.0 基底 ed8119957）。出版阻斷優先，不得等待。依交接單 Steps 執行：cargo check --workspace--tests、cargo test --test sa043_permission_prompts --no-fail-fast 0 失敗、commit（訊息含 SA-043-backport-v0.10.0）、由 lead 執行 backport-register.sh --seal SA-043-backport-v0.10.0 後 forward-merge 到 release/v0.10.0。
