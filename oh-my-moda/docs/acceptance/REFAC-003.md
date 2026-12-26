# 驗收實測 REFAC-003（REQ：無 REQ（Source＝使用者指示，Acceptance Criteria 見 handoff/REFAC-003-swe-20262363.md §驗收 L1～L6）；部署 ommd @ 0d439bc9d；qa 實測 2026-12-27 05:22；腳本 oh-my-moda/tests/acceptance/REFAC-003.sh）

| # | 驗收條件 | 驗證指令 | 真實輸出摘要 | 實測結果 |
|---|---|---|---|---|
| 1 | L1 逐行核對：切檔前 `settings.rs` 與切檔後 `settings.rs` + `settings/*.rs` 非空白行多重集，去掉 `mod`/`use`/可見度修飾後無遺失 | `git show ceec3f7f6^:.../settings.rs` vs `git show ceec3f7f6:.../settings.rs` + `settings/*.rs`（去 `mod`/`use`/可見度修飾後比對多重集） | `L1 settings: pre=1202 post=1222 遺失=0 多出=20`；多出為 `#[cfg(test)] use std::fs`、`pub use` 膠水、`impl Settings {}` 外殼、11 行 `//!` 檔頭說明（皆已說明，非實質遺失） | ✅ |
| 2 | L2 測試清單切檔前後相同 | `cargo nextest list --workspace`（或各測試執行檔 `--list`，排序後 diff） | ⏭ SKIP：cargo-gate 僅允許 swe worktree/CI 執行 cargo，本沙盒 exit 3；swe 已在 main 上 diff 無輸出（3,876 個） | ⏭ |
| 3 | L3 完整測試通過，數量與切檔前相同 | `cargo test --workspace` | ⏭ SKIP：cargo-gate 阻止沙盒執行 cargo test；swe 已通過 3,867 passed / 0 failed / 9 ignored，合計 3,876 | ⏭ |
| 4 | L4 `python3 -I scripts/py/module_lint.py` 通過；`settings.rs` 不再列於基準 | `python3 -I scripts/py/module_lint.py --repo <沙盒>` | `MODULE-LINT OK 1099`；baseline 不再列出 `settings.rs` | ✅ |
| 5 | L5 `cargo check --workspace --tests` 無新增警告 | `cargo check --workspace --tests` | ⏭ SKIP：cargo-gate 阻止沙盒執行 cargo；swe 切檔前後各 156 個警告，新增 0；併入 main 後 154 個（2 個來自 main），新增 0 | ⏭ |
| 6 | L6 讀取 `settings.rs` 的地方（`regress_home_guard.py`、`sa202.rs` 等）不受影響 | `rg settings.rs regress_home_guard.py sa202.rs` | `regress_home_guard.py` 僅在註解提及 `settings.rs`（不讀取檔案）；`sa202.rs` 不讀取 `settings.rs`；`scripts/` 未改 | ✅ |

## 不符合與疑點
- #2/#3/#5 ⏭：cargo-gate 環境限制，沙盒不可執行 cargo；非 ommd 缺陷，部署 bin 已由 CI 建出並部署（ommd @ 0d439bc9d，本輪部署）。證據以 swe 在 main 上已完成的 L2/L3/L5 結果補充。

QA 實測：PASS（待 PM 判定）
