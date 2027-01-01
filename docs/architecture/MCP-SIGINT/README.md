# 回合中按 Ctrl+C：stdio MCP 伺服器收到什麼

2027-01-01。ommd `0.0.0-main.gb696c428b`（已部署版）、CC 2.1.358。bwrap 斷網、假 HOME、loopback stub、假金鑰。重跑：`bash run.sh > out.txt`。

情境：模型串流中（stream）、MCP 工具執行中（mcp）、Bash 執行中（bash）。伺服器分兩種：攔截並記錄訊號（log）、SIGINT 用預設處置（default）。

| | ommd | CC 2.1.358 |
|---|---|---|
| 伺服器行程群組 | 與 ommd 相同 | 與 CC 相同 |
| 三種情境按 Ctrl+C | 伺服器收到 **SIGINT** | 沒有收到訊號 |
| default 伺服器 | **結束**；下一回合呼叫失敗（`process exited (signal: 2 (SIGINT))` 或 `is not running`），沒有重啟 | 存活，下一回合呼叫成功 |
| MCP 呼叫進行中 | 沒有送 `notifications/cancelled` | 送 `notifications/cancelled`（`reason: "AbortError: user-cancel"`） |

原因（依原始碼，main `7d735549a`）：回合期間終端保留 ISIG（`oh-my-moda-cli/src/turn_interrupt/esc_watch.rs` 開頭說明），Ctrl+C 由終端送給整個前景行程群組；stdio MCP 伺服器在 `oh-my-moda-mcp/src/connection.rs` 啟動時沒有另開行程群組。

未測：`-p`、Esc、真的 MCP 伺服器、LSP 與其他常駐子行程。`out.txt` 中 CC 的 `Calling srv N times` 是 stub 在中斷後重複回工具呼叫所致；CC 的 stream 情境中斷後提示回到輸入框，下一句接在後面（`GO-STREAMGO-AGAIN`）。
