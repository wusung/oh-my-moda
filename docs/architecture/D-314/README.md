# D-314：Claude Code plan mode 權限實測（2.1.358，2026-12-29，lead）

方法：本機 stub 當模型端點，固定回傳指定的 `tool_use`，讀取下一次請求中的 `tool_result` 原文，並檢查檔案是否改變。隔離 HOME、假金鑰、`-p`、`disableAutoMode: "disable"`、`--model claude-sonnet-4-5`。每一格都確認工具呼叫確實送出。

| 模式 | 工具 | 規則 | 執行 | 工具結果 |
|---|---|---|---|---|
| default | Write、Edit | allow | 是（對照） | 成功 |
| default | Bash `touch` | allow Bash | 是（對照） | 成功 |
| default | Write | 無 | 否 | `Claude requested permissions to write to …, but you haven't granted it yet.` |
| plan | Write | 無 | 否 | `Cannot write to <路徑> while in plan mode.` |
| plan | Write、Edit | allow | **否** | `Cannot write to <路徑> while in plan mode.` |
| plan | Bash `touch` | 無 | 否 | `touch in '…' needs approval. …`（一般的核准要求，不是 plan 專用訊息） |
| plan | Bash `touch` | allow `Bash` 或 `Bash(touch:*)` | **是** | 成功 |
| plan | Bash `touch` | allow `Bash`＋deny `Bash(touch:*)` | 否 | `Permission to use Bash with command … has been denied.` |
| default | MCP（`readOnlyHint` 為 false 或 true） | 無 | 否（對照） | `Claude requested permissions to use …` |
| default | MCP `readOnlyHint: false` | allow | 是（對照） | 成功 |
| plan | MCP `readOnlyHint: false` | 無、allow | **否** | `Cannot call mcp__box__put while in plan mode.` |
| plan | MCP `readOnlyHint: true` | 無 | 否 | `Claude requested permissions to use …`（一般的核准要求） |
| plan | MCP `readOnlyHint: true` | allow | **是** | 成功 |

- `Write` 同時有 allow 與 deny 時，工具直接從清單移除，沒有工具呼叫可觀察。
- 未測：互動核准、子代理、沒有宣告 `readOnlyHint` 的 MCP 工具。

重跑（輸出目錄須為空的沙盒，`mcp.py` 放同一目錄）：`env -i HOME=<沙盒> PATH="$PATH" LANG=C.UTF-8 python3 -I probe-builtin.py <沙盒> <claude 執行檔>`；MCP 與 Edit 用 `probe-edit-mcp.py`，須設 `ENABLE_TOOL_SEARCH=false`（腳本已設），否則 MCP 工具延後載入，不會送出。
