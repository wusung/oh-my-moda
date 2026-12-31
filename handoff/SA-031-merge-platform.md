**Task ID:** SA-031
**PR:** #1028 https://github.com/wusung/oh-my-moda/pull/1028
**分支：** SA-031-swe-20262681
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-031-swe-20262681
**Head：** b1f4226df269269856194ce67d4d5725e7bdd9c3
**標題：** -p 支援 --input-format stream-json 多輪輸入
**開立：** task_pr.py 2026-12-30 09:23:51（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要（SA-031 第 2 批，REQ-031 FR-031-01、03～05）

`ommd -p` 新增 `--input-format text|stream-json`。`stream-json` 讓其他程式以一個行程進行多輪對話：stdin 每行一則使用者訊息，每個回合輸出 `system/init`、過程事件與一個 `result`。

- 收到一則就開始處理，不等 stdin 關閉。所有回合屬於同一個會話；用量只計該回合，`total_cost_usd` 累計。
- 回合進行中送達的訊息會排隊：執行工具期間的併入該回合，其餘在回合結束後合併成下一個回合。
- 無法解析的一行立即以結束碼 1 結束，包括回合進行中；其他情況的結束碼依最後一個回合。
- `/usage`、`/compact`、`/code-review` 等指令以 `result` 回覆，不結束執行。
- `--replay-user-messages` 在這個模式輸出帶有 `uuid` 的事件。
- 沒有進行中的回合時，SIGINT 以最後一個回合的結束碼結束；SIGTERM 仍以訊號結束。

行為依 Claude Code 2.1.358 的本機實測（隔離 HOME、假金鑰、無外網）。

## 與需求文件不同、以 Claude Code 為準

- **`result` 可能少於訊息數量。** REQ 寫「每則一個 `result`」；Claude Code 會合併排隊中的訊息。兩則一起送時仍是兩個。
- **結束碼依最後一個回合。** REQ 寫「任一輪失敗即非 0」；Claude Code 在失敗後又成功時為 0。

## 與 Claude Code 不同

- SIGINT 中止回合後結束碼為 1（Claude Code 為 0），與 ommd 現有的 `-p` 一致（AC-168-29）。
- 圖片等非文字區塊不送出，以 `is_error` 的 `result` 說明：ommd 目前只能送文字。
- 控制請求一律回覆不支援。Agent SDK 啟動時會送 `initialize`，因此還不能用它驅動 ommd。
- 不處理 `assistant` 訊息、`shouldQuery`、`priority`，也不依 `uuid` 去除重複。

## 不相容變更

沒有。未使用 `--input-format` 時，行為不變。

## 不在這個 PR

控制協定（REQ-043）；`stream-json` 未加 `--verbose` 的提示（REQ-012 FR-012-10），目前不加也能執行。

## 重構

`-p` 的本機指令與回合結果原本印完就結束行程，現在拆成「回傳結果」與「印出並結束」，單次執行與多輪共用。單次執行的輸出與結束碼不變，由既有測試確認。

## 測試（GitHub Actions）

- 單元測試 `stream_input`：解析、錯誤訊息、合併規則、不等 EOF。
- 端到端 `sa031_stream_input`、`sa031_stream_errors`：涵蓋 AC-031-03～10、13、20、AC-034-07，以及中斷、接回會話、`/compact`、`--json-schema`、排隊與合併。
- `oh-my-moda-agent` 與 `oh-my-moda-cli`：`--lib` 與整合測試整套。
- `oh-my-moda-cli` 的 `main.rs` 底下的單元測試（例如 `args/tests.rs`），開 PR 前的快速測試跑不到，只由本 PR 的 CI 執行。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1028 36370773fcd8f36749216b1c217747a8cc32ea8e（pr_merge.py）
