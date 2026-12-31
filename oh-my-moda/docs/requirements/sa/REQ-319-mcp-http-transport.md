# REQ-319：會話支援遠端 MCP 伺服器（HTTP、SSE）

**狀態：** PM 已採用，OQ-1～10 全部照建議裁決（2026-12-23）。**任務：** SA-359（High，目標 v0.12.0）；OQ-2 另立 SA-360，OQ-8 另立 SA-361；D-208 併入第 3 批。
**來源：** https://code.claude.com/docs/en/mcp 、MCP 規格 2025-11-25（ https://modelcontextprotocol.io/specification/2025-11-25/basic/transports ）；CC 2.1.357 實測。
**相關：** REQ-287（工具接線）、REQ-299（`${VAR}` 展開）、REQ-293（`.mcp.json` 核准）、REQ-115、REQ-295（禁止與允許的伺服器）、REQ-066（`ommd mcp` 子命令）、REQ-263（登入提示）、REQ-122（Server message）、REQ-314（`instructions`、prompt）、REQ-261（事件訂閱）、REQ-255（TLS）。

# 功能描述
`type` 為 `http` 或 `sse` 的 MCP 伺服器，在會話中可以和 stdio 伺服器一樣使用：連線、列出工具、呼叫工具、讀取資源。

# 使用者故事
- 作為從 Claude Code 搬來的使用者，我希望原本的遠端 MCP 設定在 ommd 直接可用。
- 作為遠端 MCP 使用者，我希望金鑰只送給我設定的主機；登入過期或伺服器故障時，看得懂該怎麼處理。

# 現況（ommd main 建置，stub 實跑，2026-12-23）

| 項目 | 結果 |
|---|---|
| 會話使用 `http`、`sse` 伺服器 | 不送出任何請求；stderr 顯示 `HTTP MCP transport not yet supported`，會話繼續，沒有工具 |
| 互動模式，stdio 伺服器 8 秒後才回應 | 畫面 8.6 秒後才出現（`attach_mcp` 等待所有伺服器，`crates/oh-my-moda-agent/src/tool/mcp/mod.rs`） |
| `ommd mcp list` 遇到 HTTP 200 的 HTML 頁面 | 顯示「可達」（誤判） |
| `ommd mcp list` 遇到 401、403 | 「不可達（HTTP 401 …）」，沒有提示需要登入 |
| `ommd mcp login` | 沒有 PKCE；`state` 固定為 `ommd` 且不檢查；不做動態註冊；換 token 的請求送 JSON，標準要求表單格式；不存 refresh token 與到期時間 |
| 存下的 token | 只以伺服器名稱為鍵（`mcp-credentials.json`），沒有任何功能使用它。直接拿來用時，另一個專案的同名伺服器會收到這個 token |

# Claude Code 行為（2.1.357）
未標示者為本機 stub 實測（隔離 HOME、假金鑰、`-p`），〔文〕為官方文件。

## 通訊

| # | 情境 | 結果 |
|---|---|---|
| C1 | 連線順序 | `server/discover`（探測 2026-07-28 版協定）→ `initialize`（`protocolVersion: 2025-11-25`）→ `notifications/initialized` → GET 開啟推送串流 → `tools/list`、`resources/list` |
| C2 | 標頭 | POST 送 `Accept: application/json, text/event-stream`；`initialize` 之後每個請求都帶 `MCP-Protocol-Version` 與 `Mcp-Session-Id`（伺服器有給時） |
| C3 | 伺服器選 `2025-03-26` | 後續標頭用 `2025-03-26` |
| C4 | 伺服器選 `1999-01-01` | 連線失敗：`Server's protocol version is not supported: 1999-01-01` |
| C5 | 回應為 JSON 或 SSE | 都支援 |
| C6 | 回應串流中先來 `ping`、`roots/list`、進度通知 | `ping` 回空結果，`roots/list` 回專案目錄，不支援的方法回 `-32601`；之後照常取得結果 |
| C7 | GET 回 405 | 照常使用 |
| C8 | 推送 `notifications/tools/list_changed` | 重新送出 `tools/list` |
| C9 | 回應串流中斷，已收到事件 `id` 與 `retry: 300` | 約 0.3 秒後以 GET 加 `Last-Event-ID` 接續，工具呼叫成功 |
| C10 | 回應串流中斷，沒有事件 `id` | 工具錯誤：`MCP server "s" never answered tool "echo". The outcome is unknown: …`，不重送 |
| C11 | 帶 session id 的請求回 404 | 重新 `initialize`，重送該呼叫一次；仍是 404 時：`MCP server "s" session expired` |
| C12 | 沒有 session id 時 `tools/call` 回 404 | 工具錯誤，不重試 |
| C13 | `-p` 結束 | 不送 DELETE（互動模式未確認） |
| C14 | 單一回應超過 16 MB | 停止讀取，工具錯誤說明可能已執行；連線保留 |

## 舊式 SSE 與類型

| # | 情境 | 結果 |
|---|---|---|
| C15 | `type: "sse"` | GET 開啟串流，取得 `endpoint` 事件後 POST 到該網址 |
| C16 | `endpoint` 指向其他來源 | 連線失敗：`Endpoint origin does not match connection origin` |
| C17 | `type: "http"`，伺服器只支援舊式 SSE（POST 回 404、405） | 自動改用舊式 SSE，工具可用 |
| C18 | 只有 `url`，沒有 `type` | 略過該伺服器並回報設定錯誤 |

## 標頭與認證

| # | 情境 | 結果 |
|---|---|---|
| C19 | `headers` 與 `${VAR}` | 每個請求都送。未設定的變數保持 `${UNSET}` 原文；`ANTHROPIC_API_KEY` 讀成空字串 |
| C20 | 設定了 `Authorization`，連線時回 401 | 失敗：`Server rejected the configured Authorization header (HTTP 401)…`，不進行 OAuth |
| C21 | 設定了 `Authorization`，工具呼叫回 401 | `MCP server "s" rejected the Authorization header in its config (update it, then run /mcp to reconnect)` |
| C22 | 沒有憑證，連線時回 401（有 OAuth metadata）或 403 | 狀態 `needs-auth`；互動模式顯示 `⚠ 1 MCP server needs authentication · run /mcp` |
| C23 | token 未過期 | 每個請求帶 `Authorization: Bearer …` |
| C24 | token 已過期，有 refresh token | 先換新 token 再連線，並存檔 |
| C25 | 連線時或工具呼叫時回 401，有 refresh token | 換新 token，重送一次，成功 |
| C26 | 更新後仍 401，或沒有 refresh token | `MCP server "s" needs you to sign in again (run /mcp to re-authenticate)` |
| C27 | token 被拒且沒有 refresh token，伺服器允許匿名 | 不帶 token 連線成功，刪除舊 token |
| C28 | token 的鍵 | 名稱加上 `type`、`url`、`headers` 的雜湊；設定不同就讀不到 |
| C29 | `mcp login` | 動態註冊、PKCE（S256）、隨機 `state`、`resource` 參數；換 token 用表單格式；存下 refresh token、到期時間、client id、issuer，檔案權限 0600 |
| C30 | token 端點 | 只接受 HTTPS 或本機位址〔文〕 |

## 重新導向

| # | 情境 | 結果 |
|---|---|---|
| C31 | 同來源 307 | 跟隨，標頭全部保留 |
| C32 | 跨來源 307、308 | 跟隨。`Authorization` 不送（設定的標頭與 OAuth token 相同），**但 `X-Api-Key` 等其他標頭與工具參數會送到新主機**；不送 `Referer` |
| C33 | 跨來源 301、302 | 改成 GET 送到新主機（一樣帶 `X-Api-Key`），連線失敗 |

## 失敗、逾時與啟動

| # | 情境 | 結果 |
|---|---|---|
| C34 | 連線被拒、5xx | 標示失敗後在背景重試；互動模式 30 秒內共嘗試 4 次，間隔約 1.7、2、5 秒。文件寫「最多重試三次」 |
| C35 | 401、403、404、JSON-RPC 錯誤 | 不重試 |
| C36 | `tools/list` 回 500 | 短暫間隔後重試，第 3 次成功時工具可用 |
| C37 | `tools/call` 回 500、503、429 | 不重試，工具錯誤：`Error POSTing to endpoint: boom` |
| C38 | `tools/call` 回 JSON-RPC 錯誤 | 工具錯誤，內容為伺服器的 `message` |
| C39 | HTTP 200 但內容為 HTML | `Unexpected content type: text/html` |
| C40 | `MCP_TOOL_TIMEOUT=3000`，或伺服器設定 `timeout: 2000` | 到時中止，送出 `notifications/cancelled`：`MCP server "s" tool "echo" timed out after 3s` |
| C41 | `tools/call` 沒有回應 | 60 秒內沒有收到回應標頭：`The operation timed out.`。已開啟串流但沒有內容：閒置逾時，預設 5 分鐘〔文〕；`CLAUDE_CODE_MCP_TOOL_IDLE_TIMEOUT=4000` 實測約 30 秒才中止，訊息寫 `sent no response or progress for 30s`（文件的下限是 1 秒，推測每 30 秒檢查一次） |
| C42 | 會話中斷線 | 最多重連 5 次，間隔從 1 秒起加倍〔文〕 |
| C43 | 互動模式，伺服器 10 秒後才回應 | 1 秒內可輸入，訊息立即送出，不等伺服器 |
| C44 | `-p`，伺服器 12 秒後才回應 | `--mcp-config` 的伺服器會等到連上；`.mcp.json` 的約 2 秒後開始第一輪，狀態為 `pending` |
| C45 | 初始化逾時 | `MCP_TIMEOUT`，預設 30 秒 |

## 核准、政策與顯示

| # | 情境 | 結果 |
|---|---|---|
| C46 | `deniedMcpServers`、`allowedMcpServers` 的 `serverUrl` 不允許 | 沒有任何請求；`Warning: MCP server blocked by enterprise policy: s` |
| C47 | 未核准的 `.mcp.json` | `mcp list` 不連線。**`-p` 在已信任的資料夾會直接連線** |
| C48 | `instructions` | HTTP 伺服器的使用說明也送給模型 |
| C49 | `/mcp` 伺服器頁，`initialize` 回 JSON-RPC 錯誤 | `Status: ✘ failed`，`Issue: <message>` |

# 功能需求

## 第一批：Streamable HTTP
- **FR-319-01 連線：** `http` 伺服器先依 REQ-261 FR-261-09 送 `server/discover` 探測（D-333 起）；舊版伺服器依 C1 的順序連線。舊版握手的 `protocolVersion` 送 `2025-11-25`；接受伺服器回覆 `2025-11-25`、`2025-06-18`、`2025-03-26`、`2024-11-05`，其他版本視為連線失敗並顯示版本。
- **FR-319-02 請求：** 每則 JSON-RPC 訊息一個 POST。標頭依 C2，版本用協商後的值。支援 JSON 與 SSE 兩種回應；`Content-Type` 可帶參數，SSE 接受 CRLF、多行 `data` 與註解。其他類型視為錯誤。通知收到任何 2xx 都算成功。
- **FR-319-03 範圍：** `tools/list`（含分頁）、`tools/call`、`resources/list`、`resources/read`、`instructions`（REQ-314）與 stdio 結果相同。命名、權限、hook、輸出上限沿用既有程式，不得另寫一份。
- **FR-319-04 伺服器送來的請求：** 回應串流中的 `ping`、`roots/list` 依 C6 回覆，其他方法回 `-32601`。
- **FR-319-05 session：** 保存並送出 `Mcp-Session-Id`。帶 session id 的請求收到 404 時，重新初始化並重送一次。同時有多個請求收到 404 時只初始化一次。session id 不寫入 log。
- **FR-319-06 標頭：** 每個請求都送 `headers` 展開後的值，展開規則依 REQ-299（含 FR-299-05 的憑證類變數）。`Accept`、`Content-Type`、`Mcp-Session-Id`、`MCP-Protocol-Version` 由 ommd 決定，設定不得覆寫。標頭名稱或值無效時連線失敗，只顯示標頭名稱。
- **FR-319-07 重新導向：** 只跟隨同來源的 307、308；「同來源」的判定與 `model_client_builder` 相同（含同主機 http 轉 https）。跨來源時停止，新主機不得收到任何請求，並顯示目標的主機與埠。一律不送 `Referer`。301、302、303 視為錯誤，提示更新設定的網址。
- **FR-319-08 核准與政策：** 下列檢查都在解析 DNS 與連線之前完成：`.mcp.json` 核准、`allowedMcpServers`、`deniedMcpServers`、`--strict-mcp-config`、設定檔損毀（REQ-115 FR-115-13）。`-p` 遇到未核准的伺服器也不連線。
- **FR-319-09 逾時：**
  - 初始化：`MCP_TIMEOUT`，預設 30 秒，涵蓋整個連線程序。
  - 工具呼叫總時間：伺服器設定的 `timeout`（毫秒，至少 1000，較小的值忽略並警告）優先，其次 `MCP_TOOL_TIMEOUT`，再其次為現行預設 10 分鐘。
  - 閒置：遠端伺服器 5 分鐘沒有任何回應或進度時中止，可由 `CLAUDE_CODE_MCP_TOOL_IDLE_TIMEOUT` 調整，低於 1 秒以 1 秒計，`0` 為停用；到時即中止，不必比照 CC 的延遲；伺服器的 `timeout` 較長時以它為準。等待回應標頭的時間也算閒置，不另設 60 秒上限（OQ-10）。
  - 逾時或使用者中斷時，送出 `notifications/cancelled` 並關閉串流；這個通知失敗不影響會話。
- **FR-319-10 不得重複執行：** `tools/call` 除了 FR-319-05（404）與 FR-319-15（401）的一次重送，不得自動重送。送出後斷線時，錯誤要說明「可能已執行，重做前先確認」。
- **FR-319-11 回應大小：** 單一訊息上限 16 MB，邊讀邊計算；超過時停止讀取，該呼叫失敗，連線保留。錯誤回應的本體最多讀 64 KB，顯示時截斷為 500 字元。
- **FR-319-12 錯誤訊息：** 包含伺服器名稱與原因：連線被拒、DNS、TLS、逾時、HTTP 狀態碼、內容類型錯誤、JSON-RPC 的 `code` 與 `message`。
  - 所有輸出（畫面、stderr、模型、debug log）中的展開值換回 `${VAR}`，token 與 `Authorization` 的值遮蔽；網址顯示設定的寫法，`user:pass@` 遮蔽。
  - 伺服器提供的文字移除控制字元，並標示來源（REQ-122 FR-122-06、07）。
- **FR-319-13 健康檢查：** `mcp list`、`mcp get` 使用同一個連線程式。HTML 回應不得判為可達；401、403 依 FR-319-17 顯示。`Server message`（REQ-122）取自同一結果。
- **FR-319-14 TLS 與代理：** 使用 `crates/oh-my-moda-model/src/tls` 的 HTTP client；`HTTPS_PROXY`、`NO_PROXY` 照常生效。只接受 `http`、`https` 網址。

## 第二批：啟動、重試與推送
- **FR-319-18 背景連線：** 適用遠端與 stdio 伺服器。
  - 互動模式：畫面與輸入不等 MCP；連上後，工具與 `instructions` 從下一個模型請求開始提供。
  - `-p`：`--mcp-config` 的伺服器等到成功、失敗或 `MCP_TIMEOUT`；其他來源最多等 2 秒，之後繼續在背景連線。
  - `--permission-prompt-tool` 所在的伺服器一律等到有結果。
- **FR-319-19 首次連線重試：** 連線被拒、逾時、5xx、429 時最多重試 3 次，間隔 1、2、4 秒，429 依 `Retry-After`（上限 30 秒）。401、403、404、JSON-RPC 錯誤與重新導向被拒不重試。`-p` 等待時間的上限不因重試延長。
- **FR-319-20 探索重試：** `tools/list`、`resources/list` 遇到連線錯誤或 5xx 時最多重試 3 次；4xx 與逾時不重試。
- **FR-319-21 推送串流：** 初始化後以 GET 開啟；405 表示伺服器不提供，不警告。收到 `list_changed` 後更新清單（FR-287-11）。斷線時重連，間隔從 1 秒起加倍，上限 30 秒，收到資料後重設。這條串流失敗不影響工具呼叫。
- **FR-319-22 接續：** 回應串流中斷且已收到事件 `id` 時，依 `retry`（預設 1 秒，上限 30 秒）以 GET 加 `Last-Event-ID` 接續，最多 5 次，總時間受 FR-319-09 限制。沒有事件 `id` 時依 FR-319-10 回報。
- **FR-319-23 會話中斷線：** 最多重連 5 次，間隔從 1 秒起加倍；仍失敗時標為失敗，保留工具名稱，下次呼叫時再試一次連線。

## 第三批：OAuth token
- **FR-319-15 使用 token：** 設定沒有 `Authorization` 時才使用 `ommd mcp login` 的 token。
  - 到期前 60 秒內先更新。收到 401 且有 refresh token 時，更新並重送一次。
  - 同一伺服器同時只更新一次；多個 ommd 行程以檔案鎖避免重複使用 refresh token。
  - 沒有 refresh token 時，不帶 token 再連線一次；成功則刪除舊 token 並繼續使用。
- **FR-319-16 綁定：** token 只能用於取得它的伺服器網址。鍵為名稱加上展開後 `url` 的 SHA-256；檔案不得含展開後的網址。舊格式（只有名稱）不使用，提示重新登入，並在下次登入或登出時移除。
- **FR-319-17 需要登入：** 401，或沒有設定 `Authorization` 時的 403，狀態為「需要登入」。
  - 訊息：`MCP server "<名稱>" needs you to sign in: run ommd mcp login <名稱>`。互動模式依 REQ-263 提示；`-p` 在 stderr 印一行，會話繼續。
  - 設定了 `Authorization` 時，改為說明設定的標頭被拒，不提示登入。
  - 403 帶 `insufficient_scope` 時，寫出伺服器要求的 scope。
  - 會話中不自動註冊用戶端，也不開啟瀏覽器。
- **FR-319-24 `mcp login`：** 補齊 C29：PKCE（S256，伺服器宣告不支援時中止）、隨機 `state` 並核對、`resource` 參數、沒有 client id 時動態註冊、換 token 用表單格式、存下 refresh token、到期時間、client id 與 token 端點。
  - metadata 的 `issuer` 必須與授權伺服器相符。token 端點只接受 HTTPS 或本機位址。
  - OAuth 請求不跟隨跨來源重新導向，不送 `Referer`；這部分涵蓋 D-208。
  - 檔案權限 0600，以暫存檔改名的方式寫入。`mcp logout`、`mcp remove` 刪除該伺服器的紀錄。

## 第四批：舊式 SSE
- **FR-319-25 `type: "sse"`：** 依 C15。`endpoint` 必須與設定的網址同來源，否則連線失敗。FR-319-03、04、06～12、15～23 一併適用，但沒有 session id 與接續；串流中斷時，等待中的呼叫依 FR-319-10 回報。
- **FR-319-26 自動改用：** `type: "http"` 的 `initialize` 收到 400、404、405，且內容不是 JSON-RPC 錯誤時，改試舊式 SSE；也失敗時，顯示原本 POST 的錯誤。

# 非功能需求
- **NFR-319-01：** 沒有遠端伺服器時，啟動時間與模型請求不變。
- **NFR-319-02：** 遠端伺服器全部無回應時，互動模式出現輸入列的時間增加不超過 100 ms（第二批）。
- **NFR-319-03：** 傳輸層獨立成檔，stdio、HTTP、SSE 實作同一個介面；日後的 WebSocket（D-087）只新增一個檔案。
- **NFR-319-04：** 結束時不等待遠端伺服器：進行中的請求直接關閉，不送 DELETE（C13）。

# 驗收標準
全部使用隔離 HOME、本機 stub、假金鑰。「B 主機」為另一個埠的 stub，須檢查它的完整請求紀錄。

## 第一批
- AC-319-01（FR-01、02）：JSON 與 SSE 各一次 → 不認得 `server/discover` 的 stub 在探測後依序收到 C1 的請求，標頭符合 C2；工具結果進入模型請求。伺服器選 `2025-03-26` → 後續標頭為該值；選 `1999-01-01` → 失敗，訊息含版本。
- AC-319-02（FR-02）：`application/json; charset=utf-8`、CRLF 的 SSE、分成兩行的 `data`、通知回 200 → 都正常。`text/html` → 失敗，訊息含 `text/html`。
- AC-319-03（FR-03）：`tools/list` 分兩頁 → 工具齊全；`ReadMcpResourceTool` 取得內容；deny `mcp__s__echo` → 沒有 `tools/call`。`instructions` → 出現在模型請求（SA-351 的 HTTP 案例）。
- AC-319-04（FR-04）：呼叫途中送 `ping`、`roots/list`、`sampling/createMessage` → 依序得到空結果、專案目錄、`-32601`，工具成功。
- AC-319-05（FR-05）：第一次 `tools/call` 回 404 → 重新初始化並成功；一直 404 → 只重送一次，工具錯誤。兩個呼叫同時收到 404 → `initialize` 總共兩次。
- AC-319-06（FR-06）：`headers` 含 `Bearer ${T}`、`${UNSET}`、`<${MODA_API_KEY}>` → 收到展開值、`${UNSET}`、`<>`。設定 `Accept: x` → 仍為 C2 的值。值含換行 → 失敗，訊息只有標頭名稱。
- AC-319-07（FR-07）：伺服器設定 `Authorization` 與 `X-Api-Key`，網址路徑含假金鑰。A 對 `initialize`、`tools/call` 各回 307、308、302 到 B → B 沒有收到任何請求，訊息含 B 的主機與埠，不含假金鑰。同來源 307 → 成功，沒有 `Referer`。
- AC-319-08（FR-08）：未核准的 `.mcp.json`（互動與 `-p`）、`serverUrl` 被禁止、不在允許清單、managed 設定檔損毀 → stub 的連線數為 0。核准後 → 正常。
- AC-319-09（FR-09）：`MCP_TOOL_TIMEOUT=3000`、`timeout: 2000` 各一次 → 在設定時間加 1 秒內中止，stub 收到 `notifications/cancelled`。閒置上限 3000：沒有內容 → 4 秒內中止；每秒有進度通知、共 6 秒 → 成功。不送回應標頭 70 秒後才回 JSON → 成功。
- AC-319-10（FR-10）：`tools/call` 收到後斷線、回 500、回 503 → stub 都只收到一次；斷線的錯誤含「可能已執行」的說明。
- AC-319-11（FR-11）：30 MB 回應 → 工具錯誤，行程記憶體增加少於 64 MB，下一次呼叫成功。
- AC-319-12（FR-12）：網址、標頭都引用 `T=FAKE-SECRET`。連線被拒、DNS 失敗、逾時、401、500（本體回傳收到的標頭）、JSON-RPC 錯誤（含 ANSI 序列）→ stdout、stderr、模型請求、debug log 都不含 `FAKE-SECRET` 與 ESC 字元，並可區分原因。
- AC-319-13（FR-13）：`mcp list` 對 200 HTML → 失敗；401 → 需要登入；JSON-RPC 錯誤 → 含 `code` 與 `message`。
- AC-319-14（FR-14）：`ftp://` 網址 → 失敗，沒有連線。`HTTP_PROXY` 指向 stub → 請求經過 proxy；加上 `NO_PROXY` → 直接連線。

## 第二批
- AC-319-15（FR-18、NFR-02）：互動模式（pty），`initialize` 延遲 10 秒，HTTP 與 stdio 各一 → 1 秒內可輸入並送出；連上後的下一個模型請求含該工具。
- AC-319-16（FR-18）：`-p`，延遲 5 秒：`--mcp-config` → 第一個模型請求含工具；已核准的 `.mcp.json` → 約 2 秒後送出第一個模型請求。永不回應且 `MCP_TIMEOUT=3000` → 約 3 秒後繼續，結束碼 0。
- AC-319-17（FR-19、20）：前兩次回 503 → 連線成功；401、404 → 只嘗試一次。`tools/list` 前兩次回 500 → 工具可用。
- AC-319-18（FR-21）：GET 回 405 → 沒有警告。推送 `tools/list_changed` → 下一個模型請求為新工具。GET 串流一直斷線 → 工具呼叫照常，重連間隔遞增。
- AC-319-19（FR-22）：送出 `id` 與 `retry: 300` 後斷線 → GET 帶 `Last-Event-ID`，工具成功，`tools/call` 只有一次。
- AC-319-20（FR-23）：會話中停止 stub 再啟動 → 之後的呼叫成功；一直停止 → 標為失敗，會話可繼續。

## 第三批
- AC-319-21（FR-24）：stub 核對 `code_verifier`、`state`、`resource`、表單格式與動態註冊 → 登入成功，檔案權限 0600，輸出不含授權碼與 token。`state` 不符、`issuer` 不符、token 端點為非本機的 `http://` → 失敗，沒有換 token 的請求。
- AC-319-22（FR-15）：C23～C27 各一次 → 結果與表相同，每次最多更新一次、重送一次。兩個 ommd 同時遇到過期 token → token 端點只收到一次更新請求。
- AC-319-23（FR-16）：在專案甲登入 `s` 後，專案乙的 `s` 指向 B 主機 → B 收到的請求沒有 `Authorization`。舊格式的檔案 → 不送出 token，提示重新登入。檔案不含展開後的網址。
- AC-319-24（FR-17）：401 → 訊息含 `ommd mcp login s`，`-p` 結束碼 0，stub 沒有收到 `/register`。設定了 `Authorization` → 訊息不提示登入。403 帶 scope → 訊息含該 scope。
- AC-319-25（FR-24）：metadata 與 token 端點各回 307 到 B → B 收不到授權碼、token 與 `Referer`。

## 第四批
- AC-319-26（FR-25）：`type: "sse"` → 工具可用，標頭正確；`endpoint` 指向 B、GET 被導向 B → 失敗，B 沒有收到請求；呼叫途中斷線 → 錯誤含「可能已執行」，不重送。
- AC-319-27（FR-26）：`type: "http"` 連到舊式伺服器 → 工具可用。兩者都不支援 → 顯示原本的 404。

# 與 Claude Code 的差異（待 PM 裁決）

| OQ | 差異 | 理由與建議 |
|---|---|---|
| OQ-1 | 跨來源重新導向一律不跟隨；CC 會跟隨，只拿掉 `Authorization`（C32） | 金鑰常放在 `X-Api-Key` 等自訂標頭，工具參數也可能含機密。**建議採用（ommd 自訂）**，與 D-115 一致。代價：靠跨主機轉址的伺服器要改設定網址，訊息會寫出目標 |
| OQ-2 | 不支援 2026-07-28 版協定，不送 `server/discover`（**已由 REQ-261 FR-261-09、D-333 取代**） | 伺服器能以既有版本連線時沒有影響。**建議另立任務（Low）** |
| OQ-3 | `-p` 不連線未核准的 `.mcp.json`；CC 在已信任的資料夾會連線（C47） | 交接單要求，並與 REQ-293 現況一致。**建議維持** |
| OQ-4 | 只有 `url` 時當成 `http`；CC 略過（C18） | D-207 已決定。**維持** |
| OQ-5 | token 的鍵只含名稱與網址；CC 另含 `type` 與 `headers`（C28） | 改標頭不必重新登入，安全性不變。**建議採用（ommd 自訂）** |
| OQ-6 | 連線遇到 401 時不做探索與動態註冊；CC 會（實測對沒有 OAuth 的伺服器也送出 `/register`，並把錯誤顯示成註冊失敗） | 會話只需要知道要登入，註冊留給 `mcp login`。**建議採用（ommd 自訂）** |
| OQ-7 | 工具呼叫總時間預設 10 分鐘；CC 約 28 小時 | 現行值，stdio 相同。**建議維持**，可由 `timeout` 調整 |
| OQ-8 | `headersHelper` 不在本項 | 會執行設定檔指定的命令，需要信任檢查。**建議另立任務**；本項遇到時警告一行，只用 `headers` 連線 |
| OQ-9 | 背景連線同時套用到 stdio（FR-319-18） | CC 相同；目前慢的 stdio 伺服器會擋住畫面。只改遠端會留下兩套啟動程序。**建議一起改** |
| OQ-10 | 60 秒沒有回應標頭時不中止；CC 會中止（C41） | 以 JSON 回應的伺服器要等工具做完才送標頭，超過 60 秒的工具在 CC 必定失敗。改由 5 分鐘閒置上限處理。**建議採用（ommd 自訂）** |

# 分批建議

| 批 | 內容 | 依賴 | 合入後的效果 |
|---|---|---|---|
| 1 | FR-319-01～14 | 無 | HTTP 伺服器可用，含標頭認證。啟動時間受 `MCP_TIMEOUT` 限制，與現行 stdio 相同 |
| 2 | FR-319-18～23 | 1 | 啟動不受伺服器影響，可重試與重連 |
| 3 | FR-319-15～17、24 | 1 | 需要 OAuth 的伺服器可用 |
| 4 | FR-319-25、26 | 1、2 | 舊式 SSE |

- 四批都建議放 v0.12.0。時程不足時只延第 4 批：官方已將 SSE 標為淘汰，而且第 1 批完成後，同時支援兩種傳輸的伺服器已可使用。
- 第 1、2 批合入前後，`type: "sse"` 維持「尚未支援」的訊息，直到第 4 批。
- 第 3 批合入前，401 的訊息只說明「需要認證，可在 `headers` 設定」，不提示 `mcp login`，因為登入後的 token 還不能使用。

# 與其他任務的關係
- **SA-351：** 程式不需再改；HTTP 案例由 AC-319-03 補驗。
- **SA-352：** prompt 走同一個請求介面，合入順序不限；後合入者補一個 HTTP 案例。
- **REQ-122：** 錯誤來源改為 FR-319-13 的共用結果。
- **D-208：** 由第 3 批涵蓋；先單獨完成也可以，內容相同。
- **D-210：** 互不影響。
- **D-087（WebSocket）：** 不在本項，沿用 NFR-319-03 的介面。
- **SA-336（沙盒網路）：** MCP 連線由 ommd 本身送出，不在 Bash 沙盒內，`allowedDomains` 不適用。stdio 伺服器也不受影響。

# 其他不在本項
claude.ai connector、MCP tasks、elicitation、工具清單的磁碟快取（`MCP_DISCOVERY_CACHE`）、`/mcp` 面板的重新連線與登入操作。
