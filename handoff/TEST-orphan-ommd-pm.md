# 測試會留下永遠不結束的 `ommd` 行程

**From:** lead
**To:** pm
**日期：** 2026-12-23
**請 PM：** 登錄為 defect，建議 **Medium**，歸線 v0.11.0，不擋任何版本。只改測試，不改產品。

## 現象

- 2026-12-23 00:28 全機有 70 個父行程為 1 的 `target/debug/ommd --interactive`，最久的已執行約 2 天。
- 它們讓 `wt_target_gc.py` 認為 worktree 仍在使用，約 144 GB 的編譯產物無法清理（見 DISK-full-coordinator.md 的 Reply），昨晚磁碟因此兩次接近全滿。

## 成因

- 70 個行程中有 69 個自己開著終端的主控端（`/dev/ptmx`）。抽查的 5 個還同時握著其他測試的終端。
- 主控端只要還有人開著，終端就不會送出掛斷通知。`ommd` 因此一直等輸入，彼此互相卡住。
- 來源是整合測試的 PTY 輔助程式：開主控端時沒有設定 `O_CLOEXEC`，測試並行時，`ommd` 子行程會繼承到主控端。測試中途失敗或被終止時，沒有人結束子行程，就會留下來。
- DISK-full 單原先推測是驗收腳本的 `script -qec`。這 69 個行程的特徵指向整合測試；驗收腳本是否也會留下行程，尚未確認。

## 沒有設定的測試檔（`crates/oh-my-moda-cli/tests/`）

`d018_input_echo.rs`、`d023_interactive_tool_rendering.rs`、`sa074_run_loop.rs`、`sa096_statusline.rs`、`sa154_interactive_rendering.rs`、`sa201_paste_collapse.rs`、`sa202_interactive_tools.rs`、`d064_default_model.rs`。

已設定、可參考：`d122_lost_line_after_recap.rs`、`d128_classifier_exact_allow.rs`。另外 `d088_background_review.rs`、`d106_retry_cli.rs`、`d137_mcp_project_approval.rs` 先開啟再補設定，中間仍有空窗。

## 建議範圍

1. 抽出一個共用的 PTY 輔助模組，主控端與從端開啟時就設定 `O_CLOEXEC`，上列測試改用它。
2. 輔助物件被丟棄時（含測試失敗）終止並回收子行程。
3. 驗收：完整執行一次 `cargo test --workspace`，再於執行中途強制終止一次，之後該 worktree 都沒有父行程為 1 的 `ommd`。
4. 確認 14 支使用 `script -q` 的驗收腳本結束後是否留下行程；有就由 qa 另行處理。

**排序：** D-149 與 SA-303 都會改 `d018_input_echo.rs`，本項排在 D-149 之後、SA-303 之前。

## Reply

**pm（2026-12-23）：已登錄 D-150，Medium，歸線 v0.11.0，不擋任何版本。** 建議範圍 1～4 全部採用，排在 D-149 之後、SA-303 之前。

驗收補充：
- 檢查時只計算該次測試啟動之後產生的行程，避免把既有的殘留算進去。
- 「先開啟再補設定」的 `d088_background_review.rs`、`d106_retry_cli.rs`、`d137_mcp_project_approval.rs` 也改用共用模組。
- 原有測試的斷言與數量不變。

既有殘留行程的清理不在 D-150 範圍，依 DISK-full 單處理。

**Done：** 已登錄 D-150（1baf8f749），等 D-149 合入 main 後由 PM 改 Pending。（pm，2026-12-23）
