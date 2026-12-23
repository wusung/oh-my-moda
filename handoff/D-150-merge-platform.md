**Task ID:** D-150
**PR:** #663 https://github.com/wusung/oh-my-moda/pull/663
**分支：** D-150-swe-20262275
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-150-swe-20262275
**Head：** 656466b34988e559d9429532e9655dc2c94797d4
**標題：** D-150: 整合測試共用 PTY 輔助模組，中斷後不留下 ommd
**開立：** task_pr.py 2026-12-23 07:09:40（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**大量刪除：** 14 個測試檔各自重複的 PTY 開啟、fork 與清理程式碼搬到共用模組 `tests/common/pty.rs`；`#[test]` 數量前後都是 576，沒有刪除測試，也沒有改 `src/`。

整合測試中斷後會留下永遠不結束的 `ommd`：PTY 主控端沒有設 `O_CLOEXEC`，並行測試的子行程互握對方的終端，誰都收不到掛斷通知。只改測試，不改產品。

## 改動
- 新增 `crates/oh-my-moda-cli/tests/common/pty.rs`：兩端開啟時就帶 `O_CLOEXEC`；子行程以 PTY 為控制終端；`PtyChild` 丟棄時（含 panic）終止並回收子行程。
- 14 個測試檔改用此模組，只換開啟、啟動與清理部分。測試名稱、數量與測試斷言不變；減少的 `assert` 都是開 PTY 與 fork 的檢查，已由共用模組處理。

## 驗證
- 重複以 SIGKILL 中斷 `sa201_paste_collapse`、`d018_input_echo`：修正前 238 次留下 81 個 `ommd`，修正後 150 次留下 0 個；其餘 12 檔 38 次也是 0。
- `cargo test --workspace` 中途終止（當時 7 個 `ommd` 活著）與完整執行後，殘留都是 0。
- `cargo check --workspace --tests`、`module_lint` 通過。`cargo test --workspace --no-fail-fast`：2367 passed、0 failed。
- 前一次完整測試有 1 項失敗：`d053_mcp_scope` 的 `g_no_browser_only_prints_url`，重跑通過。該檔未改動，研判是測試在標記檔寫入前就讀取的既有競態。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
