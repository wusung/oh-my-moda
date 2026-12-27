# 驗收實測 REFAC-006（REQ：無 REQ（Source＝使用者指示，Acceptance Criteria 見 handoff/REFAC-006-swe-20262364.md §驗收 L1～L6）；部署 ommd @ 0d439bc9d；qa 實測 2026-12-27 05:22；腳本 oh-my-moda/tests/acceptance/REFAC-006.sh）

| # | 驗收條件 | 驗證指令 | 真實輸出摘要 | 實測結果 |
|---|---|---|---|---|
| 1 | L1 逐行核對：切檔前 `loop_.rs` 與切檔後 `loop_.rs` + `loop_/*.rs` 非空白行多重集，去掉 `mod`/`use`/可見度修飾後無遺失 | `git show e469909c4^:.../loop_.rs` vs `git show e469909c4:.../loop_.rs` + `loop_/*.rs`（去 `mod`/`use`/可見度修飾後比對多重集） | `L1 loop_: pre=1025 post=1045 遺失=0 多出=20`；多出為 2 行 `#[cfg(test)] use`、`pub use` 膠水、5 個 `impl AgenticLoop {}` 外殼、`}` 外殼、6 行 `//!` 檔頭說明（皆已說明，非實質遺失） | ✅ |
| 2 | L2 測試清單切檔前後相同 | `cargo nextest list --workspace`（或各測試執行檔 `--list`，排序後 diff） | ⏭ SKIP：cargo-gate 僅允許 swe worktree/CI 執行 cargo，本沙盒 exit 3；swe 已在 main 上 diff 無輸出（3,934 個） | ⏭ |
| 3 | L3 完整測試通過，數量與切檔前相同 | `cargo test --workspace` | ⏭ SKIP：cargo-gate 阻止沙盒執行 cargo test；swe 已通過 3,925 passed / 0 failed / 9 ignored，合計 3,934 | ⏭ |
| 4 | L4 `python3 -I scripts/py/module_lint.py` 通過；`loop_.rs` 單檔違規已從基準移除（顯示 MOVED） | `python3 -I scripts/py/module_lint.py --repo <沙盒>` | `MODULE-LINT OK 1099`；`loop_.rs::run` 顯示 MOVED、數值不變；`loop_.rs` 單檔違規已從基準移除 | ✅ |
| 5 | L5 `cargo check --workspace --tests` 無新增警告 | `cargo check --workspace --tests` | ⏭ SKIP：cargo-gate 阻止沙盒執行 cargo；swe 切檔前後各 154 個警告，新增 0、減少 0 | ⏭ |
| 6 | L6 讀取 `loop_.rs` 的地方不受影響（`tool/file_access/tests.rs` glob `**/loop_.rs`，`classifier.rs`/`plan_mode.rs` 註解） | `ls .../loop_.rs`；`rg loop_\.rs classifier.rs plan_mode.rs` | `loop_.rs` 檔案仍在，glob 目標存在；`classifier.rs`/`plan_mode.rs` 僅在註解參考 `loop_.rs`（不讀取檔案） | ✅ |

## 不符合與疑點
- #2/#3/#5 ⏭：cargo-gate 環境限制，沙盒不可執行 cargo；非 ommd 缺陷，部署 bin 已由 CI 建出並部署（ommd @ 0d439bc9d，本輪部署）。證據以 swe 在 main 上已完成的 L2/L3/L5 結果補充。

QA 實測：PASS（待 PM 判定）
