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

**Commit：** 2210ac4e9（REQ-319、README）、307728f5a（閒置逾時修正）。只改文件。
**依據：** CC 2.1.357 以本機 stub 實測約 70 個情境（隔離 HOME、假金鑰），對照表 C1～C49；C30、C42 與閒置預設 5 分鐘只有文件依據，C13 的互動模式未確認，已在表中標示。

**實測中需要注意的發現：**
1. `ommd mcp login` 目前不符合 OAuth 標準：沒有 PKCE、`state` 固定且不檢查、換 token 送 JSON 而非表單。只讓會話讀取 token 不夠，登入流程要一起修（第三批）。
2. 存下的 token 只以伺服器名稱為鍵。直接使用時，另一個專案的同名伺服器會收到 token，因此 FR-319-16 要求綁定網址，舊檔需重新登入。
3. CC 跨主機重新導向時只拿掉 `Authorization`，`X-Api-Key` 等標頭與工具參數仍會送到新主機。
4. 慢的 stdio 伺服器會擋住 ommd 互動畫面（實測 8.6 秒），第二批一起處理。

**舊式 SSE：** 建議同版、獨立成第四批；時程不足時只延這批。

**待 PM 裁決（REQ-319 OQ-1～10，各附建議）：**
- OQ-1 跨來源重新導向一律不跟隨（ommd 自訂）
- OQ-2 不支援 2026-07-28 版協定，另立任務（Low）
- OQ-3 `-p` 不連線未核准的 `.mcp.json`（CC 會連）
- OQ-4 只有 `url` 時當成 `http`，維持 D-207
- OQ-5 token 鍵為名稱加網址（ommd 自訂）
- OQ-6 會話遇到 401 不做探索與註冊（ommd 自訂）
- OQ-7 工具呼叫總時間維持 10 分鐘
- OQ-8 `headersHelper` 另立任務
- OQ-9 背景連線同時套用到 stdio
- OQ-10 60 秒沒有回應標頭時不中止（ommd 自訂）

**分批：** 1 Streamable HTTP（FR-01～14）→ 2 啟動與重連（FR-18～23）、3 OAuth（FR-15～17、24）→ 4 舊式 SSE（FR-25、26）。1 可單獨合入；2、3 只依賴 1；4 依賴 1、2。

**Done：** REQ-319 與 README 已提交，待 PM 裁決 OQ-1～10。
