**Task ID:** SA-420
**PR:** #1157 https://github.com/wusung/oh-my-moda/pull/1157
**分支：** SA-420-pr1b-swe-20262775
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-420-pr1b-swe-20262775
**Head：** af070377e98fee83452af3e57f948c91ab29386e
**標題：** MCP 工具呼叫可取消、閒置時中止，預設總時限改為約 28 小時
**開立：** task_pr.py 2027-01-01 02:52:50（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-420
**分支:** SA-420-pr1b-swe-20262775

MCP 工具呼叫被中斷或逾時時通知伺服器，長時間沒有回應時中止，並把預設總時限改為與 Claude Code 相同（SA-420 第 1 張 PR）。

**stdio 與 WebSocket**

- 請求逾時或被中斷（例如按 Esc）時送 `notifications/cancelled`。
- `tools/call` 期間沒有收到伺服器任何訊息超過上限就中止：stdio 預設 30 分鐘，WebSocket 預設 5 分鐘。`CLAUDE_CODE_MCP_TOOL_IDLE_TIMEOUT` 可調整，`0` 停用；伺服器的 `timeout` 較長時以它為準。
- 寫入途中被中斷時會把整行寫完，不會留下半行而弄壞後續訊息。

**預設總時限（所有連線方式）**

- 工具呼叫由 10 分鐘改為 100,000,000 毫秒（約 28 小時）。以前持續回報進度的長時間工具會在 10 分鐘時被中止；現在沒有回應的呼叫由閒置上限中止。
- 資源清單等其他請求仍是 10 分鐘。`MCP_TOOL_TIMEOUT` 有設定時兩者都套用；伺服器的 `timeout` 仍優先。

已知限制：訂閱串流在寫入中被丟棄時，登記會留到下一個事件送不出去才移除。

既有測試只調整前置設定（同步縮短工具呼叫的時限），斷言沒有改。

## 測試

Commit `af070377e`（其他相關測試由本 PR 的 CI 執行）：

- oh-my-moda-mcp `全部`：216 項通過（run 53015381465）
- oh-my-moda-agent `mcp`：9 項通過（run 53019275149）
- oh-my-moda-cli `mcp`：285 項通過（run 53019731486）

🤖 Generated with [Claude Code](https://claude.com/claude-code)
