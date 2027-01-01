**Task ID:** SA-420
**PR:** #1223 https://github.com/wusung/oh-my-moda/pull/1223
**分支：** SA-420-pr1-swe-20262775
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-420-pr1-swe-20262775
**Head：** 76bc088b3e6a27bd67ec5e12a224533b1cd516bf
**標題：** MCP stdio 與 WebSocket：中斷時通知伺服器，長時間無回應時中止
**開立：** task_pr.py 2027-01-02 02:06:32（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-420
**分支:** SA-420-pr1-swe-20262775

MCP 的 stdio 與 WebSocket 伺服器：工具呼叫被中斷或逾時時通知伺服器，長時間沒有回應時中止（SA-420 第 1 張 PR）。

- 請求逾時或被中斷（例如按 Esc）時送 `notifications/cancelled`。
- `tools/call` 期間沒有收到伺服器任何訊息超過上限就中止：stdio 預設 30 分鐘，WebSocket 預設 5 分鐘。`CLAUDE_CODE_MCP_TOOL_IDLE_TIMEOUT` 可調整，`0` 停用；伺服器的 `timeout` 較長時以它為準。
- 寫入途中被中斷時會把整行寫完，不會留下半行而弄壞後續訊息。
- 工具呼叫的總時限仍是 10 分鐘，所以 stdio 的 30 分鐘閒置上限在預設下不會先到；總時限由下一張 PR 調整。
- 已知限制：訂閱串流在寫入中被丟棄時，登記會留到下一個事件送不出去才移除。

## 測試

Commit `76bc088b3`（其他相關測試由本 PR 的 CI 執行）：

- oh-my-moda-mcp `全部`：212 項通過（run 53177003074）
- oh-my-moda-cli `mcp`：305 項通過（run 53177379757）

🤖 Generated with [Claude Code](https://claude.com/claude-code)
