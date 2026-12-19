**Task ID:** SA-203-backport-v0.7.0-lintfix（rel-swe；出版阻斷優先）
**From:** rel-triage（出版阻斷單 RELEASE-fail-v0.7.0-rc.1-triage.md 裁決）
**To:** rel-swe-20261667
**Background:** v0.7.0-rc.1 出版 DEPLOY FAIL：module_lint 檢查發現 backport 分支合併後，`oh-my-moda/crates/oh-my-moda-agent/src/agent.rs::run` 從基準 110 行增長到 166 行（SA-203-backport-v0.7.0 引入最大增長），超過模組化基準（FN_MAX=100，基準值 110）→ lint FAIL → release-bin skipped → 沒有可用的 CI 執行檔 → DEPLOY FAIL。main 上 agent.rs::run = 110（與基準一致，lint pass）。必須在 backport 分支上拆分 `run` 為 ≤100 行的子函式，否則 release.sh 下一輪仍會 lint FAIL。
**分支／worktree：** SA-203-backport-v0.7.0 ／ /home/ubuntu/Workspace/oh-my-moda-wt/SA-203-backport-v0.7.0（oh-my-moda 子目錄）。該分支已 seal @ 0d69a1a7c，需在此分支上 commit 修復後重新 `--seal`。
**根因：** SA-203 cherry-pick bf49153 將 agent.rs::run 從 110 行擴大至 166 行，未拆分子函式，觸碰 module_lint 基準。
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/AGENTS.md，回覆 hash 與行數。
2. Read 本交接單與 RELEASE-fail-v0.7.0-rc.1-triage.md 的 Reply 區（根因與裁決）。
3. 在 /home/ubuntu/Workspace/oh-my-moda-wt/SA-203-backport-v0.7.0/oh-my-moda/crates/oh-my-moda-agent/src/agent.rs 拆分 `pub async fn run`（目前 166 行，第 485 行起）為 ≤100 行的私有子函式（AGENTS.md 模組化規則：單一函式 ≤ 100 行，目標 500 行/檔，此處僅拆分 run 函式不改行為）。
4. 在 worktree 的 oh-my-moda 子目錄跑 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast`（貼最後的 test result 行；有失敗先修到通過；CI 仍為最終判定）。
5. `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-203-backport-v0.7.0 commit -m "SA-203: 拆分 agent.rs::run 為子函式以符合 module_lint 基準（修復 v0.7.0-rc.1 DEPLOY FAIL）" -- oh-my-moda/crates/oh-my-moda-agent/src/agent.rs`（指定檔案路徑，禁止 git add -A / git commit -a）。
6. 由 rel-triage 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/backport-register.sh --seal SA-203-backport-v0.7.0` 重新登記 head。
7. release.sh 下一輪合併更新後的 SA-203-backport-v0.7.0 並重試 v0.7.0-rc.1。
**範圍規則：** 僅拆分 agent.rs::run，不改其他行為；不改 .github/、scripts/、build.rs、Cargo.lock；不整檔格式化。
**Notes:** 不要載入其他 skill（例外：專案 skill oh-my-moda-workflow）；不自行合併；不直接執行 gh；完成後回覆 herdr tab list 與交接單路徑。
