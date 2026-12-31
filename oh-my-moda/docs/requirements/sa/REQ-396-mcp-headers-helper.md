# REQ-396：MCP 伺服器的 `headersHelper`

**狀態：** 已採用（PM 2026-12-31）。**任務：** SA-361。OQ-1～6 全部照建議；OQ-1、3、4、6 與 Claude Code 不同，屬安全例外（OQ-1 與 D-116 一致），OQ-2 的警告為 ommd 自訂。
**來源（2026-12-31）：**
- 官方 https://code.claude.com/docs/en/mcp.md 「Use dynamic headers for custom authentication」
- 官方 https://code.claude.com/docs/en/errors.md 「headersHelper not run」
- CC 2.1.357 實測：`bwrap --unshare-all`（斷網）、隔離 HOME、loopback stub、假金鑰。腳本 `probe.py`、`run.sh` 與逐情境輸出在 `/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-361/`，下表「檔」欄是 `out/<名>.txt`。

**相關：** REQ-319（HTTP／SSE，OQ-8 另立本項）、REQ-293（資料夾信任）、REQ-299（`${VAR}` 展開）、REQ-332（代理內嵌伺服器）、REQ-115、REQ-295（伺服器政策）、REQ-334（外掛 `userConfig`）。

# 功能描述
`http`、`sse`、`ws` 伺服器可設定 `headersHelper`：一個命令。連線時執行它，把它印出的標頭併入請求，用於短期 token、內部 SSO 等。

# 使用者故事
- 我的 MCP 伺服器只收短期 token，設定一個取 token 的腳本後，不必手動改設定。
- 我 clone 陌生的 repo，其中 `.mcp.json` 的命令在我信任該資料夾之前不會執行，也拿不到我的金鑰。

# 現況（main，2026-12-31 讀原始碼）
`McpServerEntry`（`crates/oh-my-moda-config/src/mcp.rs`）沒有 `headersHelper` 欄位，全部 crate 沒有這個字串：欄位被 serde 忽略，沒有警告。backlog SA-361 列寫「SA-359 遇到這個欄位時警告一行」，程式中沒有這個警告。

# Claude Code 行為

## 文件寫明
- "The command must write a JSON object of string key-value pairs to stdout"
- "Claude Code runs the command in a shell and gives up on it after 10 seconds"
- "Dynamic headers override any static `headers` with the same name"
- "Claude Code runs the helper fresh on each connection, at session start and on reconnect … It doesn't cache the result"
- "If a tool call returns `401 Unauthorized` or `403 Forbidden`, Claude Code automatically re-runs the helper under the same rule, reconnects with the fresh headers, and retries the call once."
- "When the helper's output includes an `Authorization` header, Claude Code uses that credential as the server's authentication and doesn't fall back to OAuth for the server."
- "If the server rejects the helper's credential while connecting, Claude Code reports the connection as failed rather than marking the server as needing authentication."
- "For a server in a project `.mcp.json` or at local scope, it runs the helper only after you accept the trust dialog for the project directory the server is declared in."
- "Trust that doesn't count: a parent folder's trust, and the automatic trust a `claude -p` or SDK session gets for hooks in settings files"
- 環境變數："`CLAUDE_CODE_MCP_SERVER_NAME`"、"`CLAUDE_CODE_MCP_SERVER_URL`"（外掛另有 `CLAUDE_PLUGIN_ROOT`）
- 工作目錄依來源："The plugin's root directory"；`.mcp.json` 與 local："The project directory the server is declared in"；專案內的代理檔、SDK、`--mcp-config`："The session's primary working directory"；user、managed、repo 外的代理檔："Your configuration directory, `~/.claude`…"
- "Removed: a server in a project `.mcp.json` or in a plugin, and an inline server in an agent file from your project or from an `--add-dir` directory"；"Not removed: a server at user or local scope, in managed MCP … or supplied by the SDK or `--mcp-config`…"
- "Claude Code removes every variable from your environment whose name looks like a credential, such as a name with `TOKEN`, `SECRET`, `PASSWORD`, `KEY`, or `AUTH` in it in either letter case"（Git 的 `GIT_CONFIG_KEY_<n>` 除外）
- "If the server's `url` carries the live value of one of these variables … the `CLAUDE_CODE_MCP_SERVER_URL` value the helper receives has that part replaced with `REDACTED` as well."

## 實測

| # | 情境 | 結果 | 檔 |
|---|---|---|---|
| H1 | `.mcp.json`／local，未信任或只信任上層 | 不執行；只用靜態 `headers` 連線；`-p` 在 stderr 印一行 `MCP server 's': headersHelper not run — this workspace has no persisted trust; …` | `mcpjson-none-*`、`mcpjson-parent-appr`、`local-none`、`local-parent` |
| H2 | 同上，確切受信任 | 執行 | `mcpjson-exact-appr`、`local-exact` |
| H3 | 未核准的 `.mcp.json`，確切受信任，`-p` | **連線並執行 helper**（`mcp list` 則顯示待核准、不執行） | `mcpjson-exact-unappr`、`list-none-unappr` |
| H4 | user 來源、`--mcp-config`，未信任 | 執行 | `user`、`flag` |
| H5 | `mcp list`、`mcp get` | 同一信任規則；未信任時印 H1 那行、用靜態標頭檢查 | `list-*`、`get-none-appr` |
| H6 | 結束碼非 0（即使 stdout 是合法 JSON）、非 JSON、陣列、值不是字串、沒有輸出、超過 10 秒 | 改用靜態 `headers` 連線，狀態 `connected`；**stderr 沒有任何訊息**，原因只在 debug log | `fail`、`failjson`、`nonjson`、`array`、`nonstr`、`empty`、`timeout`（10.9 秒） |
| H7 | helper 失敗時的 stdout、stderr 內容 | 沒有出現在 debug log | `fail`、`nonjson` |
| H8 | 標頭值含換行、名稱含空白 | 伺服器 `failed`，沒有送出請求 | `newline`、`badname` |
| H9 | helper 回 `Host` | **覆寫 `Host`** | `hoststr` |
| H10 | helper 回小寫 `authorization`，靜態為 `Authorization` | 兩個值併成 `Bearer FAKE-STATIC, Bearer FAKE-DYN` | `case` |
| H11 | 工具呼叫回 401、403 | 重跑 helper、重新初始化、重送一次 | `t401`、`t403` |
| H12 | 專案來源的環境 | `ANTHROPIC_API_KEY`、`MY_REGISTRY_TOKEN`、`GH_TOKEN`、`FOO_AUTH_X` 都移除，`PLAIN_VAR` 保留 | `envproj` |
| H13 | user、`--mcp-config` 的環境 | 上述變數都保留 | `envuser`、`t401` |
| H14 | 專案來源，`url` 含 `${MY_REGISTRY_TOKEN}` | helper 收到 `…/mcp/REDACTED` | `envprojurl` |
| H15 | `deniedMcpServers` 符合 | 不執行、不連線 | `denied`、`deniedurl` |
| H16 | `--safe-mode` | 伺服器不載入，不執行 | `safe` |
| H17 | `--bare`（搭配 `--mcp-config`）、`disableAllHooks: true` | **照常執行** | `bare`、`nohooks` |
| H18 | stdio 伺服器帶 `headersHelper` | 不執行，沒有訊息 | `stdio` |
| H19 | 工作目錄 | user 來源為設定目錄；`.mcp.json`、`--mcp-config` 為專案目錄；相對路徑可用 | `user`、`envproj`、`relpath` |
| H20 | debug log 中的網址 | 印出展開後的值（含假 token）；標頭值顯示 `[REDACTED]` | `envurl` |

# 功能需求（FR）

## 執行
- **FR-396-01 欄位：** 伺服器設定接受字串 `headersHelper`，適用 `http`、`sse`、`ws`。`mcp add-json` 與設定檔改寫須保留它。stdio 忽略。不是字串或空字串時忽略並警告一次。
- **FR-396-02 執行時機：** 每次連線與重新連線（含 REQ-319 FR-319-19、23 的重試）各跑一次，不快取。以 `sh -c` 執行，stdin 關閉。健康檢查（`mcp list`、`mcp get`）用同一個程式。
- **FR-396-03 標頭合併：** stdout 必須是 JSON 物件且值全為字串。同名標頭以 helper 為準，**比對不分大小寫**，不得併成兩個值。REQ-319 FR-319-06 中由 ommd 決定的標頭，加上 `Host`、`Content-Length`、`Transfer-Encoding`、`Connection`，helper 與設定都不得覆寫，略過並警告（只印名稱）。名稱或值無效時連線失敗，只顯示標頭名稱。
- **FR-396-04 工作目錄：** user 與 managed 來源、repo 外的代理檔為 `~/.claude`（`CLAUDE_CONFIG_DIR` 有設時用它）；`.mcp.json` 與 local 為宣告它的專案資料夾；`--mcp-config`、專案內的代理檔為主工作目錄。不隨會話中的 `cd` 改變。
- **FR-396-05 環境：** 設定 `CLAUDE_CODE_MCP_SERVER_NAME`、`CLAUDE_CODE_MCP_SERVER_URL`。

## 信任與政策
- **FR-396-06 先決檢查：** REQ-319 FR-319-08 的全部檢查（`.mcp.json` 核准、允許與拒絕清單、`--strict-mcp-config`、設定檔損毀）通過後才執行 helper。被擋下的伺服器不得執行。`-p` 遇到未核准的 `.mcp.json` 不連線，因此也不執行（與 H3 不同，沿用 REQ-319 OQ-3）。
- **FR-396-07 資料夾信任：** `.mcp.json` 與 local 來源，宣告它的資料夾須確切受信任（`TrustLevel::Exact`）。只信任上層、`-p` 都不算。`--trust-workspace`、`OMMD_TRUST_WORKSPACE=1` 與互動模式家目錄的本次 Yes 視為確切受信任（使用者明確表示，ommd 自訂）。user、managed、`--mcp-config`、`--agents` 來源不受此限。代理檔內嵌伺服器沿用 REQ-332 FR-332-14。
- **FR-396-08 未執行時：** 只用靜態 `headers` 連線。`-p` 與 `mcp list`／`get` 在 stderr 每個伺服器印一次，寫出原因與信任方法（REQ-293 的方式）；互動模式寫 debug log。信任對話框選 Yes 之後才連線的伺服器照常執行 helper。
- **FR-396-17 核准畫面（PM 2026-12-31）：** `.mcp.json` 伺服器有 `headersHelper` 時，核准畫面顯示命令原文（移除控制字元）。FR-396-10 的「不得印命令內容」只適用失敗訊息。對照：沒有 `headersHelper` 的伺服器畫面不變。

## 失敗與逾時
- **FR-396-09 逾時：** 10 秒。到時終止整個行程群組。helper 結束後，不因其子行程仍握著 stdout 而繼續等待。
- **FR-396-10 失敗：** 結束碼非 0、逾時、輸出超過 64 KB、不是 JSON 物件、值不是字串、沒有輸出、無法啟動時，丟棄全部輸出，改用靜態 `headers` 連線。在 stderr（互動模式為畫面通知）每個伺服器印一行，只含伺服器名稱與原因類別，例如 `warning: MCP server "s": headersHelper failed (exit 3); connecting with static headers only`。**不得**印 helper 的 stdout、stderr、命令內容。
- **FR-396-11 重送：** 有 `headersHelper` 的伺服器，工具呼叫收到 401 或 403 時，依同一信任規則重跑 helper、重新連線、重送一次（擴充 REQ-319 FR-319-10 的例外）。仍失敗時標為需要認證。
- **FR-396-12 認證：** helper 輸出含 `Authorization` 時不走 OAuth、不使用已存的 token。連線時被拒，回報連線失敗，不提示 `mcp login`。

## 安全
- **FR-396-13 環境清除：**
  - 所有來源都移除 `SENSITIVE_ENV_VARS` 與供應商的金鑰變數（D-116，與 stdio 伺服器一致；見 OQ-1）。
  - `.mcp.json`、外掛、專案與 `--add-dir` 代理檔來源另外移除：名稱含 `TOKEN`、`SECRET`、`PASSWORD`、`KEY`、`AUTH`（不分大小寫，`GIT_CONFIG_KEY_<n>` 除外）的變數，以及 `mcp_expand/credential_names.rs` 清單中的變數。
  - 同一批來源的 `CLAUDE_CODE_MCP_SERVER_URL` 中，上述變數的展開值換成 `REDACTED`。
- **FR-396-14 遮蔽：** helper 回傳的所有標頭值視為秘密，加入該伺服器的遮蔽清單：畫面、stderr、模型、debug log、transcript 都不得出現。伺服器回應把值送回來時同樣遮蔽，成功結果與 `isError` 結果都要（PM 2026-12-31）。網址依 REQ-319 FR-319-12（不比照 H20）。值不寫入任何檔案。
- **FR-396-15 重新導向：** helper 的標頭與靜態標頭同受 REQ-319 FR-319-07 限制。
- **FR-396-16 停用：** `--safe-mode` 不載入伺服器，所以不執行。`disableAllHooks`、`--bare` 不影響明確提供的伺服器（與 CC 相同）。

## 日後項目
外掛 MCP 伺服器支援後：工作目錄與 `CLAUDE_PLUGIN_ROOT` 為外掛根目錄、依 FR-396-13 清除環境；`headersHelper` 引用 `${user_config.*}` 時該伺服器不啟動（REQ-334 FR-334-11）。

# 非功能需求
- NFR-396-01：沒有 `headersHelper` 時行為與啟動時間不變。
- NFR-396-02：互動模式中 helper 在背景連線程序內執行，不擋住畫面與輸入（REQ-319 NFR-319-02）。
- NFR-396-03：`-p` 的等待上限（REQ-319 FR-319-18）包含 helper 的時間；中斷（Ctrl+C）時一併終止 helper。

# 驗收條件（AC）
環境：隔離 HOME、本機 stub、假金鑰；helper 以寫入標記檔判定有無執行。

- AC-396-01（FR-02、03、05）：`--mcp-config`，helper 回 `Authorization` 與 `X-Dyn`，靜態有 `Authorization` 與 `X-Static` → stub 收到 helper 的 `Authorization`、兩個自訂標頭；helper 收到兩個環境變數。回小寫 `authorization` → 仍只有一個值。回 `Host` → `Host` 不變，有警告。
- AC-396-02（FR-07、08）：`.mcp.json`（已核准）與 local 各做未信任、只信任上層、確切信任 → 前兩者無標記檔、stub 只收到靜態標頭、`-p` stderr 一行；第三者有標記檔。`--trust-workspace` → 執行。
- AC-396-03（FR-06）：未核准的 `.mcp.json`（`-p`、確切信任）、`deniedMcpServers`、不在 `allowedMcpServers` → 無標記檔、stub 連線數 0。
- AC-396-04（FR-07）：user 來源、`--mcp-config`，資料夾未受信任 → 執行。
- AC-396-05（FR-09、10）：H6 各情況（helper 的 stdout、stderr 放 `FAKE-SECRET`）→ 以靜態標頭連線成功、結束碼 0、stderr 一行含原因類別、所有輸出與 debug log 不含 `FAKE-SECRET`。`sleep 30` → 約 10 秒後繼續，行程群組已結束。`sleep 30 & echo '{}'` → 立即繼續。
- AC-396-06（FR-03）：值含換行、名稱含空白 → 伺服器失敗、stub 無請求、訊息只有標頭名稱。
- AC-396-07（FR-11）：第一次 `tools/call` 回 401（另一次回 403）→ helper 共跑 2 次、呼叫成功。一直回 401 → 只重送一次。
- AC-396-08（FR-12）：helper 回 `Authorization`，連線回 401 → 失敗，沒有 OAuth 請求，不提示登入。
- AC-396-09（FR-13）：`.mcp.json` 與 user 來源各印出環境 → 前者沒有 `OMMD_API_KEY`、`ANTHROPIC_API_KEY`、`MY_TOKEN`、`FOO_AUTH_X`，有 `PLAIN_VAR`；後者沒有 `OMMD_API_KEY`、`ANTHROPIC_API_KEY`，有 `MY_TOKEN`。前者 `url` 含 `${MY_TOKEN}` → helper 收到 `REDACTED`。
- AC-396-10（FR-14、15）：stub 在 500 本體回送收到的標頭 → 所有輸出不含 helper 的值。跨來源 307 → 新主機沒有請求。
- AC-396-11（FR-04）：user、`.mcp.json`、`--mcp-config` 各印 `pwd`（在 repo 子目錄啟動）→ 依 FR-396-04。
- AC-396-12（FR-01、16、NFR-02）：stdio 帶欄位 → 不執行。`--safe-mode` → 不執行。互動模式 helper 睡 8 秒 → 1 秒內可輸入。

# 開放問題（待 PM 裁決，附建議）

| OQ | 問題 | 建議答案 |
|---|---|---|
| OQ-1 | CC 的 user、local、`--mcp-config` 來源保留 `ANTHROPIC_API_KEY`（H13）。ommd 是否照做？ | **不照做**（安全例外）：D-116 已讓 hook、stdio 伺服器拿不到 ommd 的金鑰，helper 比照。需要金鑰的腳本改讀檔案或憑證庫 |
| OQ-2 | CC 在 helper 失敗時 stderr 沒有訊息（H6），ommd 是否加一行警告？ | **加**（FR-396-10）：否則只看到伺服器回 401，查不到原因 |
| OQ-3 | CC 允許 helper 覆寫 `Host`（H9） | **不允許**（FR-396-03）：`Host` 可把請求與憑證導到同一 IP 上的其他虛擬主機 |
| OQ-4 | CC 對大小寫不同的同名標頭併值（H10） | **覆寫**：併值與文件 "override" 不符 |
| OQ-5 | 輸出大小上限：**未查到** CC 的值 | 64 KB |
| OQ-6 | `-p` 未核准的 `.mcp.json`，CC 會執行 helper（H3） | **不執行**：沿用 REQ-319 OQ-3 |

# 建議分批
單一批次（P2、M）。前置：SA-359 第 1 批（已合入）。`sse`、`ws` 依各自傳輸是否已在 main 一併接上。

# 變更紀錄
- 2026-12-31：初版（SA-361）。
