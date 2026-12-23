**Task ID:** D-150
**PR:** #663 https://github.com/wusung/oh-my-moda/pull/663
**分支：** D-150-swe-20262275
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-150-swe-20262275
**Head：** da2441397391404c3b0b9cbf9d72011f59105d3b
**標題：** D-150: 整合測試共用 PTY 輔助模組，中斷後不留下 ommd（含 D-197、D-233）
**開立：** task_pr.py 2026-12-24 01:13:57（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**大量刪除：** 27 個測試檔各自重複的 PTY 開啟與啟動程式碼改用共用模組 `tests/common/pty.rs`；沒有刪除測試，也沒有改 `src/`。

包含 **D-150、D-197、D-233**，只改測試。整合測試中斷後會留下不結束的 `ommd`：PTY 主控端沒有在開啟時設 `O_CLOEXEC`，並行測試的子行程互握對方的終端，誰都收不到掛斷通知。

## 改動
- **D-150／D-197**：新增 `tests/common/pty.rs`，兩端開啟時就帶 `O_CLOEXEC`，從端名稱用 `ptsname_r`；子行程在 guard 丟棄時（含 panic）終止並回收。
- **D-233**：
  - 其餘 14 個用 `openpty` 的整合測試也改用此模組。
  - `background_writer_cannot_race_the_cleanup` 的無限迴圈改為最多 1000 次，沙箱沒有生效時也會自行結束。原寫法在拿掉產品保護後只有約一成機率失敗，改寫後 6 次都失敗。
  - `sa314_support` 啟動的 `ommd` 隨測試行程結束；7 個測試逾時時會終止並回收 `ommd`。
- **2026-12-23 重推**：併入 main，解 `sa074_run_loop.rs`、`sa096_statusline.rs`、`sa202_interactive_tools.rs` 的衝突，保留 main 新增的 `OMMD_TRUST_WORKSPACE=1`。減少的 `assert` 是開 PTY 的檢查（已在共用模組）與改寫成 `panic!` 的逾時檢查。
- **2026-12-24 重推**：再次併入 main（含 #731、#742），解 `d213_support/mod.rs`、`sa341_hook_type_warnings/harness.rs` 的衝突，保留 main 新增的 `interactive_with`；main 新合入的 `d217_support`（`d217_*`、`d218_*` 共用）也改用共用模組。測試函式清單與 main 相同；`cargo check --workspace --tests`、`module_lint` 通過，本分支改動與受影響的 42 個測試檔 336 項全部通過。這次沒有重跑整個 workspace。

## 驗證
- `cargo check --workspace --tests`、`module_lint` 通過；246 個測試執行檔全部通過，0 failed、8 ignored。之後只再改 `sa314_support`，已重跑用到它的兩個測試檔。
- 原本沒設 CLOEXEC 的 9 檔加 `sa093_sandbox_fs` 各連跑 20 輪，0 失敗，沒有孤兒行程。
- 執行中 SIGKILL：9 檔各 2 次、`sa093_sandbox_fs` 與 `sa314_bash_output` 各 6 次，1 秒內都沒有殘留。
- 合併後第一次執行時，`d224_markdown_details` 的 `ac_315_16_copy_keeps_the_source` 逾時一次，重跑通過；本 PR 沒有改這個檔。

## 未涵蓋
- `src/` 內 3 個單元測試仍用 `openpty`。
- 其他直接啟動 `ommd -p` 的測試被 SIGKILL 時，`ommd` 可能重試一段時間才結束，沒有逐一測。

分支 `D-150-swe-20262275`，派工單 `handoff/D-150-swe-20262351.md`、`handoff/D-197-swe-20262328.md`。

**已合入：** PR #663 5416507ee9358f03e915b1b32504cb59364e4650（pr_merge.py）
