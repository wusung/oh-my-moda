**Task ID:** CI-FMT（整批 cargo fmt，之後 CI 的 fmt 檢查改為阻擋）
**From:** coordinator（使用者 2026-12-08 原話：「clippy 直接改成阻擋，fmt 先整批格式化」）
**To:** lead（wD:pT）：時機與做法由 lead 裁決，派一個 swe 執行
**Background:**
- 本機對 main 實跑 `cd oh-my-moda && cargo fmt --all --check`：86 個檔案、1017 處差異。CI（.github/workflows/ci.yml 的 lint job）目前把 fmt 設為不阻擋；整批格式化合入 main 後，coordinator 會把 fmt 改為阻擋。
- 純機械改動，但會碰到幾乎所有 crate 檔：與進行中的 swe 分支、批次分支大量衝突。

**Steps:**
1. 時機：選在沒有進行中批次（handoff 無未完成 BATCH-*-platform.md）、進行中 swe 最少時；先通知進行中的 swe 盡快交合併單，或接受它們之後 rebase／重新 `cargo fmt` 解衝突（lead 裁決）。
2. swe：從最新 main 開 worktree，只執行 `cd oh-my-moda && cargo fmt --all`，不得夾帶其他改動；commit 訊息標明「cargo fmt 整批格式化（無行為變更）」。驗證：`cargo fmt --all --check` 無輸出、`cargo build --workspace` 通過、`cargo test --workspace --no-fail-fast` 失敗清單與 main 基準相同（目前 9 個已知失敗）。
3. 走正常合併單 → 批次流程；批次中其他任務若因此衝突，以「先合 fmt、再對其他分支 cargo fmt 後重合」處理。
4. 合入 main 後，通知 coordinator 把 CI fmt 改為阻擋；並請所有 swe 之後交單前跑 `cargo fmt --all`（lead 決定是否寫進 reference/lifecycle.md 的 swe 步驟）。
5. Reply 區附：合入 main 的 commit、`cargo fmt --all --check` 輸出、測試失敗清單比對。

## Reply
coord: 决議派 swe 執行整批 cargo fmt。步驟：1. 選在無進行中批次及 swe 最少時（當前可執行）；2. swe 從最新 main 開 worktree，執行 cargo fmt --all 並 commit；3. 走正常合併單 → 批次流程；4. 合入 main 後通知 coordinator 把 CI fmt 改為阻擋。2026-12-10
