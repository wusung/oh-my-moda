**Task ID:** CI-FMT-BULK（一次性 `cargo fmt --all`，之後 CI fmt job 改為阻擋）
**From:** coordinator（使用者 2026-12-09 核准「出版阻斷修正流程依建議調整」：rustfmt 大量格式變動是 cherry-pick 衝突來源之一）
**To:** lead（wD:pT）：派 swe 執行；技術做法由 lead 裁決
**Background:**
- `.github/workflows/ci.yml` 新增 `fmt` job（`cargo fmt --all --check`），目前**不阻擋**（步驟 `continue-on-error: true`，job 摘要標「待一次性格式化後改為阻擋」）。
- 一次性全面格式化屬程式碼改動（`oh-my-moda/crates/**`），必須走 swe → 合併單 → platform 批次，不能由 coordinator 在 `pr/` 分支直接改。
- 2026-12-09 v0.2.0 FIX-LOOP 修正 cherry-pick 到 release 線時衝突，部分原因是修正分支夾帶 rustfmt 式大量格式變動；merge-guard 已對 `RELEASE-v*`／`*-backport-v*` 分支擋單檔 >300 行的非新增檔變動（`GUARD_FIX_MAX_LINES`），主幹先一次格式化完，之後的修正就不會再帶格式雜訊。
- 時機：選在沒有待正式線凍結中（`bash /home/ubuntu/Workspace/oh-my-moda/scripts/release.sh --lines` 沒有 `rc1=pending` 的線）且批次佇列空的時候，減少與進行中任務分支的衝突。
 
**Steps:**
1. 派 swe 從 main 開 worktree（分支名用 `<TaskID>-<label>`，TaskID 由 PM 在 backlog 登記，例如 `INFRA-NNN`）：`cd <worktree>/oh-my-moda && cargo fmt --all`，只做格式化，不改任何邏輯；`cargo check --workspace` 通過後 commit（訊息含 TaskID 與「cargo fmt --all，純格式化」）。
2. 合併單寫「**大量刪除：** 純格式化（cargo fmt --all）」，避免 merge-guard 的淨刪除檢查誤擋；正常走批次（CI build-test 全過、fmt job 顯示 0 處差異）。
3. 合入 main 後，交 coordinator 以 `pr/` 分支把 `.github/workflows/ci.yml` 的 `fmt` job 改為阻擋：拿掉 `cargo fmt --check` 步驟的 `continue-on-error: true`、摘要改為「（阻擋）」，同時更新 `.claude/skills/oh-my-moda-workflow/reference/scripts.md` 的 `job fmt` 列與 `scripts/tests/smoke-test.sh` S11 的 fmt 斷言（`.github/` 屬 REQUIRES-USER 路徑，需使用者核准）。
4. 通知各 swe：之後的任務分支先 `git merge main` 再 `cargo fmt --all`，避免整檔重排。
 
## Reply
coord: 决議派 swe 執行一次性 cargo fmt --all，步驟：1. 從 main 開 worktree 分支 CI-FMT-BULK-swe-<label>；2. 執行 cargo fmt --all 並 commit；3. 合併單註明 大量刪除：純格式化（cargo fmt --all）；4. 合入 main 後交 coordinator 改 fmt job 為阻擋。2026-12-10
swe 實際執行：使用既有 worktree CI-FMT-BULK-swe-bulk-fmt（分支 CI-FMT-BULK-swe-bulk-fmt）執行 cargo fmt --all，提交 5a8ec3c8，並創建合併單 handoff/CI-FMT-BULK-merge-platform.md。等待 platform 批次處理。

**Done：</p>2026-12-12，一次性 cargo fmt --all 已執行（commit 5a8ec3c8），合併單 /home/ubuntu/Workspace/oh-my-moda/handoff/CI-FMT-BULK-merge-platform.md 已建立，等待 platform 批次處理後合入 main，再由 coordinator 改 fmt job 為阻擋。**