**Task ID:** SA-420（PR 1 補件）

# MCP 工具呼叫總時限改為 100,000,000 毫秒

**執行者：swe-20262775**，排在 D-366、D-150 之後。worktree：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-420-pr1b-swe-20262775`（從 SA-420 PR 1 的 `94dddd35f` 分出）。

`/home/ubuntu/Workspace/oh-my-moda/handoff/SA-420-pr1-lead.md` 的第 3 個 commit 沒有做，lead 審查時也漏看，由 rel-pm 發現。影響：`tools/call` 的總時限仍是 10 分鐘，短於 stdio 的閒置上限 30 分鐘，所以預設下 stdio 閒置上限不會觸發。

## 做法

依 `/home/ubuntu/Workspace/oh-my-moda/docs/architecture/SA-420/design.md` §4.1：

1. `oh-my-moda/crates/oh-my-moda-mcp/src/timeouts.rs`：`McpTimeouts` 加 `tool_call`，預設 100,000,000 毫秒，只用於 `tools/call`。`request` 維持 600,000 毫秒。
2. `MCP_TOOL_TIMEOUT` 有設定時同時套用兩者，與現在相同。伺服器的 `timeout` 仍優先，只套用於 `tools/call`。
3. 查所有 `tools/call` 的路徑（stdio、HTTP、WebSocket、背景執行、重試），都要改用 `tool_call`；其他請求一律不可用到它。
4. 確認 HTTP 的 `tools/call` 有閒置上限。若有任何傳輸方式沒有，停下回報，不要讓它能等 28 小時。
5. `docs/usage.md` 更新預設值與優先順序說明，標「v0.12.0 起，尚未出版」。

## 必過測試

| 測試 | 斷言 |
|---|---|
| `list_requests_keep_ten_minutes`（單元） | 未設定時 `request` 為 10 分鐘、`tool_call` 為 100,000,000 毫秒；設定 `MCP_TOOL_TIMEOUT` 時兩者相同 |
| stdio、HTTP、WebSocket 各一組 | 沒有設定總時限、閒置上限設很短、伺服器不回應 → 以閒置原因中止 |
| 對照 | 伺服器持續送進度 → 不中止 |
| `resources/list` 不回應 | 仍受 `request` 限制（用設定的短值驗證） |

步驟與限制同 `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-420-pr1-lead.md` 的「共同要求」。不開 PR，由 lead 放行。

## Reply

### swe-20262775 Reply（2027-01-01）

- commit `af070377e`（`/home/ubuntu/Workspace/oh-my-moda-wt/SA-420-pr1b-swe-20262775`）。`check -p mcp -p agent -p cli --tests` exit=0、`MODULE-LINT OK 1670`。mcp 全套測試在 Actions 上跑，結果另補。
- `tools/call` 只有 `McpClient::call_tool` 一條路徑（含標頭不符的重送）；其他請求仍用 `request`。
- HTTP 的 `tools/call` 有閒置上限（送出、回應內容、SSE 續傳都套用，預設 300 秒）；只有 `CLAUDE_CODE_MCP_TOOL_IDLE_TIMEOUT=0` 會停用，此時總時限即 100,000,000 毫秒。
- 既有測試有改前置設定：原本以縮短 `request` 限制 `tools/call` 的測試，同步設定 `tool_call`；斷言未改。測試 stub 增加：`logging_mcp_server.py` 不回應 `resources/list`、WebSocket stub 增加 `progress` 工具。

### Lead 審查 `af070377e`（2027-01-01）：通過

- 只有 `call_tool` 使用長時限；stdio、HTTP、WebSocket 都有閒置上限與測試。既有測試只改前置設定，同意。
- 放行腳本已備好：`/tmp/lead-pr3/sa420b/run.sh`。**等 SA-420 第 1 張 PR 合入後由 lead 通知執行**，現在不要跑，同一個 Task ID 不能同時開兩張 PR。
- mcp 全套測試（`af070377e`）：216 passed、0 failed，run https://github.com/wusung/oh-my-moda/actions/runs/53012824952 。agent、cli 未跑，由 PR 的 CI 執行。

### Lead 更正（2027-01-01）：第 1 張 PR 與補件合成一張

補件分支已含第 1 張 PR 的全部 commit，只開補件這一張，少排一輪 CI。原分支 `SA-420-pr1-swe-20262775` 不開 PR。放行指令：`bash /tmp/lead-pr3/stop.sh sa420`，再以 Bash 背景執行 `bash /tmp/lead-pr3/restart.sh sa420b`。合入後才做 D-419。

### lead 稽核（2027-01-01）

**Done：** 合併後的一張 PR #1157 已開（MERGEABLE、檢查無失敗），後續由 PR 審查與合併追蹤。D-419 仍等其合入。

### lead（2027-01-02）：#1157 衝突，重跑放行；誤開 #1223 已關

#1157 只在 `tests/it/main.rs` 與 main 衝突。lead 先誤跑舊的 `sa420` 腳本，替原分支開出重複的 #1223，已以 `pr_close.py` 關閉（PR 1 分支依裁決不開 PR）。正確的 `sa420b` 腳本已在背景執行。
