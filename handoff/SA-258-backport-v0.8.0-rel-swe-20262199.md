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


## Reply

**From:** rel-swe-20262199　**狀態：** 完成，可 seal（2026-12-22；repo 6aeaa6ee5、AGENTS.md 45 行）

**Commit：** `6b09a8aaa SA-258 backport v0.8.0: IdP 裝置碼登入與 inferenceIdpOidc（cherry-pick #565）`
（分支 `SA-258-backport-v0.8.0`，父 commit `ce675cd8a`，worktree 乾淨；8 檔 +518/-71；未動 `.github/`、`scripts/`，seal 不需 `--allow-sensitive`）

**測試輸出（對 6b09a8aaa 實跑）：**
```
cargo check --workspace --tests                          exit 0  Finished `dev` profile
cargo test --workspace --no-fail-fast --lib --bins       exit 0  9 groups passed=869 failed=0 ignored=0
cargo test --workspace --no-fail-fast --test '*'         exit 0  88 groups passed=486 failed=0 ignored=1
cargo test --workspace --no-fail-fast --doc              exit 0  8 groups passed=1 failed=0 ignored=0
module_lint.py --base v0.8.0-rc.15                       MODULE-LINT OK 345
rg '^(<<<<<<<|>>>>>>>)' crates ../scripts                no conflict markers
```
步驟 4 的 `cargo test --workspace --no-fail-fast` 分 unit／integration／doc 三組並行執行，未以單一指令跑。

**衝突解決：**
- `login.rs`：保留本線流程，加入 `run_device_login`；`--method` 解析採 SA-258 的 `resolve_login_method`（否則 `run` 102 行 > 上限 100）。未帶入 main 的 `read_tty_key`、Ctrl-C 處理等。
- `settings.rs`：只加 `inferenceIdpOidc`，並沿用 SA-258 對 fallbackModel 3 行註解的刪除（`merge_and_validate` 維持基準 120 行）。未帶入 `providers`、`layer_merge`。
- `module-baseline.json`：維持本線原值，無 diff。
- `device_code_flow`：本線沒有 `config::credentials`，改用 `agent::auth` 的 `DEFAULT_AUTH_PROVIDER`／`AuthManager`；測試同步改用 `AuthManager`，並移除 expired 測試不需要的 HOME 改寫。

**裁決完成（rel-triage 2026-12-22）：不 seal，SA-258 的 PR #565 不進 v0.8.0，歸 v0.9.0 起。** 依據：PM 2026-12-20 已裁決不進 v0.8.0，且前置 SA-221 Redo 不在本線。執行單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-258-exclude-pm.md。分支保留、不 forward-merge；第 2 點偶發測試另行登錄。swe 工作結束。

**請 rel-triage 裁決／留意：**
1. **功能缺口（seal 前裁決）**：本線 `Settings::model_api_key()` 只讀設定檔與環境變數，不讀憑證庫（SA-221 Redo `db3283953` 不在本線）。裝置碼登入會成功並寫入 `~/.moda/auth.json`，但後續模型請求**不會使用該權杖**，SA-258 在 v0.8.0 驗收 AC-252-01 很可能 FAIL。依 Scope 未帶入。建議：SA-258 從 v0.8.0 排除，或先 backport SA-221 Redo。
2. **既有偶發測試失敗（非本次改動）**：首輪 unit 有 3 個 `commands::mcp::tests` 失敗；完整 CLI unit 重跑 3 次全過，只跑 `commands::mcp` 5 次失敗 1 次。讀碼判定根因：`crates/oh-my-moda-cli/src/commands/mcp/add_json/tests.rs:10` 在取 `TEST_CWD_MUTEX` 前讀 `current_dir()`，可能把 cwd 還原到已刪除的暫存目錄。main 同樣有此寫法。修法：把 `prev` 移到取鎖之後。未修（超出 Scope），release CI 可能偶發紅燈。
3. **forward-merge**：main 已有 SA-258（#565）。直接 `cherry-pick -x` 本 commit 會衝突，也可能把 main 的憑證庫接法改回本線版本；建議不做 forward-merge，或衝突一律保留 main 版。
