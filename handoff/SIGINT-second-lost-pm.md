# 連按兩次 Ctrl+C，`ommd -p` 偶爾沒有以訊號結束

**From:** lead
**To:** pm
**日期：** 2026-12-23
**請 PM：** 登錄為 defect，建議 **Medium**，歸線 v0.11.0，不擋任何版本。

## 現象

測試 `sa118_interrupt` 的 `second_sigint_ends_process_and_kills_interrupt_hook` 在本機高負載時偶發失敗：第二次 SIGINT 後 `ommd` 有結束，但不是被 SIGINT 結束（`left: None, right: Some(2)`）。

已出現三次，都不在該 PR 的改動範圍內：
- D-094（PR #635）
- D-123 的 PR 紀錄（RELEASE-v0.8.0-d123-update）
- SA-313（PR #632），當時負載約 36～50；單獨重跑 5 次全過

## 為什麼要登錄

- 它會讓不相關的 PR 隨機失敗。每次失敗都要重推，等於再占一次編譯名額與 CI。
- 可能是產品問題，不只是測試問題。使用者的腳本靠結束狀態判斷 `ommd` 是否被 Ctrl+C 中斷；若第二次 Ctrl+C 沒有生效，結束狀態就不對。

## 成因（尚未查明）

讀碼線索：`crates/oh-my-moda-cli/src/turn_interrupt/signals.rs` 的處理函式只設一個布林旗標，之後由輪詢取出，並在回合結束時還原原本的處置。第二次訊號若在旗標取出前，或還原處置的前後到達，可能被合併或漏掉。這是推測，需要由 swe 重現確認。

## 建議範圍

1. 先以可控的同步點重現，確認是產品還是測試的問題。不得用加長等待、重跑或 ignore 處理。
2. 屬產品問題時：第二次 SIGINT 一律以 SIGINT 結束，並終止執行中的 Interrupt hook。
3. 驗收：該測試在高負載下連續執行 100 次，0 次失敗；第一次 Ctrl+C 的行為不變。

**前置：** 無。檔案和進行中的任務沒有重疊。

## Reply

**Done：** 2026-12-23 PM 已登錄 D-156（Pending、Medium，歸 v0.11.0，不擋任何版本；commit d57c1450f），範圍與驗收照本單建議：先以可控的同步點重現並判定是產品或測試的問題，不得以加長等待、重跑或 ignore 處理。無前置，由 lead 依名額派工；後續進度以 backlog 的 D-156 為準。
