**Task ID:** SA-113
**來源：** 驗收實測 SA-113（REQ-094 autocompact；部署 ommd @ 106ba9f35；qa 實測 2026-12-19；腳本 oh-my-moda/tests/acceptance/SA-113.md）
**失敗項目：**
- AC-094-05：settings 設 `autoCompactWindow: "30%"`（頂層 key），新 session 仍顯示預設 50%，未生效；只有寫入 `context.autoCompactWindow: "80%"` 後才顯示 80%。違反 REQ-094 AC-094-05。
**真實輸出：** 見 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-113.md` 第 9 行（settings 30%（頂層 autoCompactWindow）→ 仍顯示預設 50%，未生效；設 80% → 顯示 80%…並寫回 `context.autoCompactWindow: "80%"`）。
**根因（推斷）：** 設定讀取僅讀取 `context.autoCompactWindow`，不讀取頂層 `autoCompactWindow`，或設定寫入寫錯路徑。與實作 `set_window`（`autocompact.rs`）及 `oh-my-moda-config` `SETTINGS_KEY = "autoCompactWindow"` 不一致。
**建議修正點：**
1. 檢查 `oh-my-moda/crates/oh-my-moda-cli/src/commands/autocompact.rs` 的 `set_window` 是否讀寫頂層 `autoCompactWindow`（而非只寫 `context.autoCompactWindow`）
2. 檢查 `oh-my-moda/crates/oh-my-moda-config/src/autocompact_window.rs` 的 `SETTINGS_KEY` 與讀取路徑是否一致（頂層 `autoCompactWindow`）
3. 本機先跑 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 都通過後 commit（CI 仍為最終判定）
4. 僅修本任務的問題；不合併、不直接執行 gh、不 prompt platform
**分類：** 實作缺陷（autocompact 設定讀取路徑不一致，驗收 FAIL）

## Reply

**裁決：** 需修正——SA-113 settings 頂層 autoCompactWindow 不生效，新 session 仍顯示預設 50%（違反 REQ-094 AC-094-05）。派出修正單給 swe-N 在原分支修（`**分類：** 實作缺陷`），推進器自動開 dev-N。
**修正單：** `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-113-verify-fail.md`
**派給誰：** swe-N（由 lead/push 規則分配，不佔功能 swe 名額）
**預計驗證方式：**
- 確認 settings 設 `autoCompactWindow: "30%"` 後新 session 預設顯示 30%
- 確認 `/autocompact 80%` 後顯示 80% 並寫回 settings
- 在 worktree 跑 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 通過
**同步登錄 defect：** Source=defect，SA-113 autocompact 設定頂層 key 不生效，驗收 FAIL，優先度高（影響 /autocompact 設定功能），依據 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-113-verify-fail.md（需 herdr agent prompt wD:pW，triage 無 herdr pane，請 lead/coordinator 協助送出）
