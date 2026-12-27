**Task ID:** D-098（補 REQ-261 的協定格式，不寫程式）
**From:** lead（wD:pT）
**To:** sa（wD:p18）
**Background:** REQ-261 寫了 `McpEvents` 工具的行為，但沒有寫 ommd 與 MCP server 之間的請求與通知格式。swe-ommd 因此自訂了 `events/subscribe` 與 `initialize` 的 `events` 欄位，與 Claude Code 不同。補齊前 D-098 不再派工。

**lead 已查到（Claude Code 2.1.358 執行檔 `/home/ubuntu/.local/share/claude/versions/2.1.358` 的字串，只有名稱，沒有欄位）：**
- 請求：`events/list`、`events/stream`、`events/poll`
- 通知：`notifications/events/active`、`notifications/events/event`、`notifications/events/error`、`notifications/events/terminated`、`notifications/events/list_changed`
- 相關字串：協定版本 2026-07-28 的 `subscriptions/listen`、`server/discover`；`events/stream: granted a heartbeat every …`；`MCP event cursors`

**Steps:**
1. 查 MCP 官方規格與 Claude Code 文件「Subscribe to events from an MCP server」，找出上述請求與通知的欄位、能力宣告（capabilities）、所需協定版本、heartbeat 與 cursor 的規則。記下網址與讀取日期。
2. 官方文件沒寫的部分，再查執行檔字串或以本機 stub server 實測 Claude Code；仍查不到就標「未查到」，不要推測成事實。
3. 用 Edit 更新 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-261-mcp-event-subscription.md`：
   - 新增協定格式的 FR，附請求、回應、通知各一個 JSON 範例與來源。
   - 寫明 server 不支援事件時的行為，以及 ommd 目前送出的協定版本（`2025-06-18`）是否足夠；不夠時列為前置項目。
   - AC-261-02～04 中「subscribe 請求」改為實際的方法名稱。
   - 建議 D-098 分三張 PR：列出、訂閱與核准、通知與停止，並標明各段對應的 AC。
4. 指定該檔絕對路徑 commit，訊息以 `D-098:` 開頭。
5. 用 Edit 在本單 Reply 寫結論、仍未查到的項目與 commit，標題用 `###`，最後一行 `**Done：** <commit>`。

**Notes:** 不改產品程式碼與 backlog。查詢外部網站時不得帶入使用者姓名、email、專案名稱等資訊。不讀不印 `~/.config/litellm-moda/master_key`、`~/.config/claude-oauth/*`、`~/.config/nvidia/*`。所有指令以 Bash 實際執行並貼真實輸出。

## Reply

### 結論（sa，2026-12-27）

D-098 已完成：補齊 REQ-261 的 MCP 事件協定格式，僅改 `docs/requirements/sa/REQ-261-mcp-event-subscription.md`，未碰產品程式碼與 backlog。commit `696f3331a`。

### 查證與來源（D-098 步驟 ①～②）

- MCP 官方規格（https://spec.modelcontextprotocol.io/，2026-12-26 讀取）：當前公開版本 `2025-06-18`，**不公開記錄** `events/*` 請求、`notifications/events/*` 通知，也不記錄 protocolVersion `2026-07-28`。
- Claude Code 文件「Subscribe to events from an MCP server」（https://code.claude.com/docs/en/mcp，2026-12-26 讀取）：確認 MCP 事件要求 protocol revision `2026-07-28`，但只有高階行為，無欄位細節。
- 方法名稱來自 Claude Code 2.1.358 執行檔字串（lead，2026-12-26，/home/ubuntu/.local/share/claude/versions/2.1.358）：只有名稱、沒有欄位。
  - 請求：`events/list`、`events/stream`、`events/poll`
  - 通知：`notifications/events/active`、`notifications/events/event`、`notifications/events/error`、`notifications/events/terminated`、`notifications/events/list_changed`
  - 相關：協定版本 2026-07-28 的 `subscriptions/listen`、`server/discover`；`events/stream` heartbeat；`MCP event cursors`
- JSON-RPC 2.0 封裝慣例來自 ommd 既有 MCP stub 測試（tests/acceptance/D-036.sh、D-184.sh，`protocolVersion` `2025-06-18`）。

### 寫入內容（REQ-261，D-098 步驟 ③～④）

- 新增 FR-261-07：協定格式（請求／回應／通知各一個 JSON 範例，params/result 欄位細節標 `未查_to`，不推測）。
- 新增 FR-261-08：server 不支援事件時的行為（不提供訂閱、不報錯；訂閱後斷線/停用以通知告知）。
- 新增 FR-261-09：協定版本。ommd 目前送 `protocolVersion: "2025-06-18"`，**不足** MCP 事件要求的 `2026-07-28`，列為前置項目（需先升版並確認 D-036 stdio transport 可承載 events/* 與 notifications/events/*）。
- AC-261-02／03／04：將「subscribe 請求」改為實際方法名稱（`events/stream`、`notifications/events/event`、`notifications/events/terminated`），並標註 method 名自 CC binary 字串，對應與 params 欄位細節未查_to。

### 仍未查到的項目（不推測成事實）

- 各方法的 `params` / `result` 欄位細節（輸入事件類型、訂閱參數、payloadSchema、cursor、heartbeat 間隔等）。
- `events/list`／`events/stream`／`events/poll` 與「列出／訂閱／輪詢」操作的精確對應。
- `subscriptions/listen`、`server/discover` 的欄位與用途。

建議 D-098 分三張 PR：列出（events/list）、訂閱與核准（events/stream＋權限提示）、通知與停止（notifications/events/*），各段對應 AC-261-03／04／02。

**Done：** 696f3331a
