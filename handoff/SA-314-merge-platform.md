**Task ID:** SA-314
**PR:** #704 https://github.com/wusung/oh-my-moda/pull/704
**分支：** SA-314-swe-20262314
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-314-swe-20262314
**Head：** 21be7b249fe01bbe18846c7bda4c360a291c1af5
**標題：** SA-314: Bash 輸出過長時存檔並給預覽
**開立：** task_pr.py 2026-12-23 13:57:04（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Bash 輸出過長時，不再把全部內容送給模型：有效結果存檔並給預覽，失敗結果只保留頭尾（REQ-294）。

## 使用者可見的行為變更（v0.11.0 起）

| 命令結果 | 預設上限 | 超過時模型收到 |
|---|---|---|
| 有效 | 30,000 字元 | 輸出大小、存檔路徑、開頭 2,000 字元 |
| 失敗 | 11,000 字元 | 輸出前 30,000 字元這個範圍的頭尾各 5,000 字元，並標示移除字數 |

- 沒有超過上限時，結果與先前相同。
- `grep`、`diff`、`test` 等命令的結束碼 1 算有效結果。
- **命令失敗且輸出超過 30,000 字元時，模型看不到最後面的內容。** 可調高 `BASH_MAX_OUTPUT_LENGTH`（上限 150,000），或把輸出導向檔案後再讀取。
- 新設定 `bashOutputMaxChars`（4,000～128,000），優先於 `BASH_MAX_OUTPUT_LENGTH`。
- 存檔位於 `<sessions 目錄>/<session-id>/tool-results/`，目錄 0700、檔案 0600，每份保留前 64 MiB，超過保留期時與會話一起刪除。**存檔可能含命令印出的機密。**
- 模型以 `read`、`grep` 讀取自己工作階段的存檔不需核准；deny 與 ask 規則仍優先。
- 輸出超過 5 GB 時終止命令並報錯。

## Review 重點

- 權限：`loop_.rs` 的免核准判定與 D-135 的受保護路徑判定並存；路徑比對在 `output_limit/store.rs`。
- 刪除：`remove_session_results` 不跟隨符號連結，只刪 ommd 建立的檔案。
- 訊號處理：`output_limit/cleanup.rs` 在啟動時安裝，用來刪除不保存會話的暫存檔。

## 測試

- 併入 D-135、SA-089 後的完整 workspace 測試：3099 passed、0 failed。
- 併入 SA-341 後的 config、hooks、model、agent、cli 測試：3088 passed、0 failed。之後再併入的 main 沒有 `crates/` 變更。
- 輸出 1 GB 時，`ommd` 的記憶體峰值比小輸出多 1.8 MB（併入 main 之前手動量測）。

不含 MCP 輸出（SA-315）與 `ommd purge`（SA-344）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #704 ac74e1620c5aae583dc54470f7d408d8d43b0e52（pr_merge.py）
