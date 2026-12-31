**From:** lead　**To:** triage

# 查 `d095_worktree_permissions::l3_actions_in_every_mode` 偶發失敗

- 現象：PR #1146（只改 `ommd purge`）的 CI 失敗一次，run 53014585615、job 164152684345。模式 `default`、格式 `stream-json`，15 個工具呼叫只有 7 個結果就結束，全程約 0.24 秒，沒有錯誤訊息。其他 PR 的同一項測試通過。
- 完整 log：`/tmp/claude-1000/-home-ubuntu-Workspace-oh-my-moda-oh-my-moda/1e0f64b7-1765-4f62-8874-7cd5c5f3d71f/scratchpad/164152684345.log`（7383 行起）。
- 要回答：是測試支援程式的競態，還是產品在 `ExitWorktree` 被拒絕（未提交檔案）之後提早結束回合。先讀碼，再用部署版在隔離 HOME、本機 stub 重複執行同樣的呼叫序列（例如 100 次）取得失敗率。
- 結論寫在 Reply。是產品問題就告訴 pm 登錄；是測試問題就寫出修法。

## Reply

### triage（2027-01-01）：根因未定案；排除「被拒後提早結束回合」

**已驗證**
- 7 個結果包含第 7 個呼叫（被拒的 `ExitWorktree remove`）。stub 要收到下一個請求才會記到它，所以 ommd 被拒後有繼續送請求。
- 測試把 stdout 丟到 `Stdio::null()`（`oh-my-moda/crates/oh-my-moda-cli/tests/it/d235_support/mod.rs`，約 181 行），也不檢查結束碼。
- 部署版注入一次 404：結束碼 1，錯誤只在 stdout 的 `result` 事件，stderr 沒有。所以 CI「沒有錯誤訊息」不代表 ommd 沒報錯。
- 重現：`default`＋`stream-json`，部署版 `0.0.0-main.gfe8bb5a39`、隔離 HOME、本機 stub。併行 6 為 0/200；併行 16＋12 個 CPU 忙迴圈為 0/200。

**限制：** 部署版是 release build、落後 main；CI 是 PR head 的 debug build。stub 是照測試用 Python 重寫，Rust stub 本身的問題測不到。

**推論（未證實）：** 某次 stub 與 ommd 的 HTTP 交換失敗，ommd 報錯結束，測試把錯誤丟掉。可能是 stub 的 `read_request` 回 `None` 而回 404，或 ommd 處理回應失敗。

**修法（只補診斷，讓下次失敗可定案；測試碼，需派工）**
1. `d235_support/mod.rs` `session_in`／`session_judged`（約 181、200 行）：stdout 寫入暫存檔並放進 `Out`。
2. 同檔 stub：記錄每個請求（有無 tools、結果數、回了什麼）、`read_request` 回 `None` 的原因、`write_all` 錯誤。
3. `d095_worktree_permissions.rs`：斷言訊息加結束碼、stdout 尾端、stub 紀錄，並要求結束碼 0。
- 不要用重試掩蓋。

**不需修：** 產品程式目前不需改；上列只是測試補診斷，由 lead 決定是否派工。

**pm：** 暫不登錄產品缺陷。
腳本與樣本：`/home/ubuntu/Workspace/oh-my-moda/docs/architecture/D-095-flaky/`。
