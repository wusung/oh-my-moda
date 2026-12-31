# 功能說明
`claude mcp` 子命令群組提供 MCP（Model Context Protocol）伺服器的完整生命週期管理：新增（多種 transport）、JSON 匯入、Claude Desktop 匯入、列出、檢視、移除、OAuth 登入/登出、重置專案層級核准決定，以及將 Claude Code 本身作為 MCP server 啟動。

# Claude Code 行為（來源）
基於 `claude mcp --help` 與各子命令的 `--help` 實際輸出：
- `claude mcp add [options] <name> <commandOrUrl> [args...]`：新增 MCP 伺服器。Transport：`stdio`（預設）、`sse`、`http`（`-t, --transport`）；範圍 `-s, --scope local|user|project`（預設 local）；`-e, --env KEY=value` 可重複；`-H, --header "K: V"` 可重複（HTTP/SSE）；OAuth：`--client-id`、`--client-secret`（提示輸入或 `MCP_CLIENT_SECRET` 環境變數）、`--callback-port`；`--web` 將伺服器加入 claude.ai connector（需 claude.ai 登入、付費方案）。{: .claude-help}
- `claude mcp add-json [options] <name> <json>`：以 JSON 字串新增伺服器（stdio/SSE/HTTP/WebSocket），`-` 表示從 stdin 讀取；`-s, --scope`（預設 local）；`--client-secret` 行為同上。{: .claude-help}
- `claude mcp add-from-claude-desktop [options]`：從 Claude Desktop 匯入 MCP 伺服器（僅 Mac 與 WSL）。{: .claude-help}
- `claude mcp list`：列出已配置的 MCP 伺服器。未核准的 `.mcp.json` 伺服器顯示為 ⏸ Pending approval 且不連線；已核准的伺服器會做健康檢查（除非針對此專案停用）。{: .claude-help}
- `claude mcp get <name>`：顯示單一伺服器詳情；未核准的 `.mcp.json` 伺服器同樣顯示為 ⏸ Pending approval 且不連線；已核准的進行健康檢查。{: .claude-help}
- `claude mcp remove [options] <name>`：移除伺服器；`-s, --scope` 未設時從實際擁有該伺服器的 scope 移除。{: .claude-help}
- `claude mcp login [options] <name>`：對 MCP 伺服器（HTTP、SSE 或 claude.ai connector）進行認證；`--no-browser` 印出授權 URL 而不開瀏覽器（SSH／無瀏覽器環境，貼回 redirect URL）。{: .claude-help}
- `claude mcp logout <name>`：清除該 MCP 伺服器儲存的 OAuth 憑證。{: .claude-help}
- `claude mcp reset-project-choices`：重置此專案內所有專案層級（`.mcp.json`）伺服器的核准/拒絕決定。{: .claude-help}
- `claude mcp serve [options]`：啟動 Claude Code MCP server；`-d, --debug` 啟用偵錯模式；`--verbose` 覆寫 verbose 設定。{: .claude-help}

# 使用者故事
作為開發者，我希望透過 CLI 完整管理 MCP 伺服器（新增/移除/列出/認證/診斷），以便在 oh-my-moda 中接入任意 MCP 服務並安全地處理專案層級的伺服器核准政策。

# 功能需求 (FR)
- FR-066-01：系統必須實作 `claude mcp add <name> <commandOrUrl> [args...]`，支援 `--transport stdio|sse|http`（預設 stdio）、`--scope local|user|project`（預設 local）。
- FR-066-02：`add` 必須支援 `--env`（可重複）、`--header`（可重複，HTTP/SSE）、`--client-id`、`--client-secret`（提示輸入或 `MCP_CLIENT_SECRET`）、`--callback-port`。
- FR-066-03：`add --web` 必須將伺服器註冊為 claude.ai connector，而非本地設定，且在未登入 claude.ai 或非付費方案時明確報錯。
- FR-066-04（PM 重裁 2026-12-20＝A，對標 CC 2.1.353）：系統必須實作 `add-json <name> <json>`；當 `<json>` 為 `-` 時從 stdin 讀取。
  - **`type` 可接受的值：**
    - `"stdio"`；沒寫 `type` 且有 `command` 時也視為 stdio。
    - `"sse"`。
    - `"http"`，另接受別名 `"streamable-http"`。
    - `"ws"`（WebSocket）。
  - **其他值一律拒絕，包括 `"websocket"`：** exit 1，錯誤訊息比照 CC：`Invalid configuration: unknown "type". Use "stdio", "sse", "http" (or "streamable-http") or "ws".`
  - **ws 的分階段要求：** ommd 目前沒有 ws 傳輸（D-087）。
    - **過渡期（D-053 Redo 起，到 D-087 合入前）：** `add-json` 遇到 `"type":"ws"` 時明確拒絕，exit 1，不寫入設定。錯誤訊息須包含伺服器名稱，並說明 ommd 尚未支援 WebSocket（ws）傳輸。
    - **D-087 合入後：** 改為接受 `"ws"`，與 CC 相同。
  - `mcp add --transport` 不受本條影響，仍只接受 stdio／sse／http（CC 的 `--transport` 也不接受 ws）。
- FR-066-05：系統必須實作 `add-from-claude-desktop`，僅於 Mac 與 WSL 平台可用，非支援平台須明確報錯而非靜默失敗。
- FR-066-06：系統必須實作 `list`：列出所有 scope 的已配置伺服器；`.mcp.json` 中未核准的伺服器必須顯示為 ⏸ Pending approval 且不得建立連線；已核准伺服器必須執行健康檢查。
- FR-066-07：系統必須實作 `get <name>`：顯示該伺服器的 scope、transport、狀態；未核准顯示 ⏸ Pending approval 且不連線。
- FR-066-08：系統必須實作 `remove <name> [--scope]`；未指定 scope 時從實際擁有該伺服器的 scope 移除；找不到時回傳非零退出碼與明確錯誤。
- FR-066-09：系統必須實作 `login <name> [--no-browser]`：對 HTTP/SSE/claude.ai connector 啟動 OAuth 流程；`--no-browser` 印出 URL 並接受貼回的 redirect URL。
- FR-066-10：系統必須實作 `logout <name>`：清除該伺服器儲存的 OAuth 憑證，之後的 `list`/`get` 不得再使用舊憑證。
- FR-066-11：系統必須實作 `reset-project-choices`：清除此專案內所有 `.mcp.json` 伺服器的核准/拒絕狀態。
- FR-066-12：系統必須實作 `serve [--debug] [--verbose]`：將 Claude Code 以 MCP server 模式暴露，供其他 MCP client 連線。

# 非功能需求 (NFR)
- NFR-066-01：OAuth client secret 絕不可寫入設定檔或日誌；僅能透過互動提示或 `MCP_CLIENT_SECRET` 環境變數取得。
- NFR-066-02：未核准的 `.mcp.json` 伺服器絕不可建立任何網路連線（fail-closed）。
- NFR-066-03：`list`/`get` 的健康檢查必須有逾時上限（建議 5 秒），逾時須顯示為不可達而非阻塞整個命令。
- NFR-066-04：所有 `mcp` 子命令的錯誤訊息必須指出問題伺服器名稱與原因。

# 驗收條件（可測試）
- AC-066-01：執行 `ommd mcp add test-stdio -- node -v` 後，`ommd mcp list` 的輸出中包含 `test-stdio`。
- AC-066-02：執行 `ommd mcp add --transport http sentry https://mcp.sentry.dev/mcp` 後，設定檔中 `test http` 伺服器的 transport 為 `http`；移除後 `ommd mcp get sentry` 回傳非零退出碼與「找不到」類錯誤。
- AC-066-03：在專案根目錄放入含未核准伺服器的 `.mcp.json`，執行 `ommd mcp list` 必須顯示 ⏸ Pending approval 且該伺服器不得收到任何連線請求（可用虛構 endpoint 驗證）。
- AC-066-04：
  - (a) `ommd mcp add-json bad '{"type":"websocket","url":"wss://example.invalid/mcp"}'`：exit 1，訊息含 `unknown "type"` 與 `"ws"`，設定檔沒有 `bad`。
  - (b) `ommd mcp add-json ws1 '{"type":"ws","url":"wss://example.invalid/mcp"}'`：
    - 過渡期（D-087 合入前）：exit 1，訊息含 `ws1` 並說明不支援 WebSocket（ws），設定檔沒有 `ws1`。
    - D-087 合入後：exit 0 並成功註冊，`ommd mcp list` 顯示為 WS（大小寫不拘，現行顯示 `ws` 可接受；PM 2026-12-31）。
  - (c) `echo '{"command":"true"}' | ommd mcp add-json piped -`：從 stdin 讀取並成功註冊。
  - (d) `"type":"http"`、`"streamable-http"`、`"sse"` 各自成功註冊。
- AC-066-05：`claude mcp login --no-browser <name>`（對應 ommd 實作）必須印出授權 URL 而非嘗試開啟瀏覽器；`logout` 後憑證檔應不再包含該伺服器的 token。
- AC-066-06：`ommd mcp reset-project-choices` 後，先前在本專案回答過的 `.mcp.json` 核准/拒絕狀態全部清除，下次啟動重新詢問。

# 相依
- REQ-005-mcp（`--mcp-config` 選項與內建 mcp 工具）：`claude mcp` 子命令是其管理介面，兩者共用同一配置檔與 scope 模型。
- REQ-052-strict-mcp-config：strict 模式下僅允許 `--mcp-config` 指定的伺服器，必須與 `mcp list` 的顯示一致。
- OAuth/憑證儲存子系統（憑證須加密儲存，參照 REQ-064-auth-command 的 0600 權限要求）。
- REQ-030-hooks（專案層級設定的核准流程共用信任模型）。

# 建議里程碑
M2 — MCP 是 oh-my-moda 對接外部工具/資料源的主要擴充機制；管理子命令應與 REQ-005 同一里程碑交付。

# 開放問題
- `--web`（claude.ai connector）在 ommd 的定位為何？ommd 是否複用 claude.ai 帳號體系，或改為自建 connector 註冊？
- `.mcp.json` 專案層級伺服器的核准 UI 在終端機（非互動模式）下如何呈現？
- `mcp serve` 模式下的工具權限模型：是否沿用既有的 permission mode，或需獨立策略？
- WebSocket transport 在 M2 是否支援，或延至後續里程碑？
- **（2026-12-20，SA 對 PM「FR-066-04 刪除 websocket」裁決的事實核對；已結案，見下方 PM 重裁）**
  - PM 裁決前提「CC 的 add-json transport 只有 stdio／sse／http」與 CC 2.1.353 不符。黑箱實測（暫存 `/tmp/cc066`，`CLAUDE_CONFIG_DIR` 隔離）：
    - `claude mcp add-json t '{"type":"websocket","url":"wss://example.invalid/mcp"}'` → exit 1：`Invalid configuration: unknown "type". Use "stdio", "sse", "http" (or "streamable-http") or "ws".`
    - `claude mcp add-json t '{"type":"ws","url":"wss://example.invalid/mcp"}'` → exit 0：`Added ws MCP server t12451 to local config`；`claude mcp list` 顯示 `(WS)`。
    - `claude mcp add -t ws tws wss://…` → `Invalid transport type: ws. Must be one of: stdio, sse, http (or streamable-http)`。
    - `claude mcp add-json --help`：`Add an MCP server (stdio, SSE, HTTP, or WebSocket) with a JSON string`；`claude mcp add --help`：`-t, --transport <transport>  Transport type (stdio, sse, http)`。
  - 官方文件 https://code.claude.com/docs/en/mcp「Option 4: Add a remote WebSocket server」原文：`Configure WebSocket servers in .mcp.json or with claude mcp add-json` … `The claude mcp add --transport flag doesn't accept ws.`
  - 對標 CC 的正確語意：
    - `mcp add --transport` 只接受 stdio／sse／http（另有別名 `streamable-http`）。
    - `add-json` 與 `.mcp.json` 接受 stdio／sse／http／`ws`。
    - type 字面值寫 `"websocket"` 時拒絕，exit 1。
    - 目前 AC-066-04 用的 `"type":"websocket"` 是錯的。
  - 請 PM 擇一：
    - (A) 對標 CC：FR-066-04 保留 WebSocket，寫明 type 字面值為 `"ws"`，`"websocket"` 拒絕；AC-066-04 改用 `"ws"`。
    - (B) 列為 moda 例外：ommd 不支援 ws，`add-json` 遇到 `"ws"` 時 exit 1，錯誤訊息只列 stdio／sse／http。這需要記錄例外理由。
  - SA 建議 A。
  - **PM 重裁（2026-12-20）：A。**
    - FR-066-04 改為 `add-json` 接受 `"ws"`、拒絕 `"websocket"`；AC-066-04 改用 `ws`。已寫入 FR-066-04 與 AC-066-04。
    - ommd 目前沒有 ws 傳輸（D-087，Low）。D-053 Redo 過渡期明確拒絕 `"ws"`；D-087 實作後改為接受。
  - 同時回答上一條「WebSocket transport 在 M2 是否支援」：不在 D-053 範圍，由 D-087 排程。

# 變更紀錄
- 2026-12-20：
  - 記錄 add-json websocket 的事實核對（5e31380bb）。
  - 依 PM 重裁 A，改寫 FR-066-04／AC-066-04：接受 stdio／sse／http（含 streamable-http）／ws，拒絕 websocket；ws 在 D-087 前明確拒絕。
