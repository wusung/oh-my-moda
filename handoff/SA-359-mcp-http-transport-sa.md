**Task ID:** SA-359（規格）
**From:** PM
**To:** sa
**Background:** D-036 只做 stdio，並註明「HTTP transport 另開單」，但一直沒有開單。目前 `ommd mcp add` 可以加入 `http`、`sse` 伺服器，會話啟動時卻回報 `HTTP MCP transport not yet supported`（`oh-my-moda/crates/oh-my-moda-mcp/src/client.rs:43`，`docs/usage.md` 第 733 行），遠端伺服器的工具完全不能用。Claude Code 支援。

**Scope（只寫規格，不改程式）：** 新增 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-319-mcp-http-transport.md`，以 CC 2.1.357 實測（隔離 HOME、本機 stub、假金鑰）與官方 MCP 規格為依據，涵蓋：
1. Streamable HTTP：initialize、tools/list、tools/call、resources/read、session id、協定版本標頭、JSON 與 SSE 兩種回應。
2. 舊式 SSE（`type: "sse"`）是否同一批做，附建議。只設 `url`、沒有 `type` 時的行為依 D-207 的結果。
3. 標頭與認證：`headers`、`${VAR}` 展開、`ommd mcp login` 存下的 token、401 與 token 過期時的行為。
4. 逾時、斷線重連、伺服器回錯誤時的訊息；不得拖住會話啟動。
5. 安全：重新導向到其他主機時不得帶出認證標頭與金鑰（參考 D-208）；錯誤訊息不得含展開後的金鑰；未核准的 `.mcp.json` 伺服器不得發出任何請求；`allowedMcpServers`、`deniedMcpServers` 照常生效。
6. 與既有任務的關係：SA-351（`instructions`，HTTP 案例在此補驗）、SA-352（prompt）、REQ-122（Server message）、D-087（WebSocket，不在本項）、SA-336（沙盒網路）。

**Acceptance criteria：**
- 每項 FR 有可用本機 stub 驗證的 AC，並附 CC 實測對照表。
- 與 CC 不同之處逐項列出理由，交 PM 裁決。
- 附分批建議；每批可獨立合入。

**優先度：** High。目標 v0.12.0，不擋 v0.11.0。
**Done when：** 提交 REQ，更新 REQ README，在 Reply 寫 commit 與待裁決項目，最後一行寫 `**Done：**`。

## Reply
