# 功能描述
`deniedMcpServers` 設定項的語義修正：以「名稱」列出的拒絕項目，現在只隱藏該名稱對應的 claude.ai connector，而不再波及同一 URL 下的其他 connector；若要封鎖同一 URL 底下的所有 connector，必須改為拒絕該 URL 本身。

# Claude Code 行為（含來源）
- Claude Code 2.1.330（2026-11-20）changelog，原文：
  - "Changed `deniedMcpServers` name entries to hide only the named claude.ai connector, not others at its URL; to block them all, deny its exact URL"
- 來源：`https://code.claude.com/docs/en/changelog`（2026-12-05 取得）。本行為針對 claude.ai connector（Claude.ai 內建連接器）與自訂 MCP server 的 URL 匹配。
- 既有 MCP 設定層級見 REQ-005-mcp、REQ-011-config-layers、REQ-052-strict-mcp-config。

## `serverUrl` 與變數展開實測（CC 2.1.355，2026-12-22）
**方法：** 隔離 HOME，以 bwrap 斷網並掛上測試用的 `/etc/claude-code/managed-settings.json`，執行 `claude mcp list`。兩輪各先跑「無規則」對照，所有 server 都列得出來。官方依據：https://code.claude.com/docs/en/managed-mcp 「How serverUrl entries match」「Environment variables in serverCommand and serverUrl entries」。

下表的 `H` 是 `staging.example.com`。

| 規則 | 隱藏 | 仍列出 |
|---|---|---|
| `https://H/*` | `https://` 下的 `H`、`H/api`、`x@H/api`、`x:y@H/api`、`H:443/api`、`H./api`、`HTTPS://STAGING…/api` | `H:8443`、`http://H`、`https://H@ok.test/api`（實際主機是 `ok.test`） |
| `https://H/api`、`https://H/api/` | `/api`、`/api/`、`/api?x=1`、`/api#f`、`/x/../api`，以及帶帳號密碼、`:443`、結尾點的寫法 | `/api2`、`/api/v2`、`/API`、`//api`、`/%61pi` |
| `https://H/api?x=1` | `/api?x=1` | `/api`、`/api?x=2` |
| `https://H/api/*` | `/api/`、`/api/v2` | `/api`、`/api?x=1` |
| `https://H`（沒有路徑） | 所有路徑 | `H:8443`、`http://H` |
| `https://H/`（路徑是 `/`） | `H`、`H/`、`H/?x=1` | `H/api` |
| `https://z@H/*`、`https://H:443/*`、`https://H./*` | 與 `https://H/*` 相同 | 同左 |
| `*://H/*` | `https` 的 443、`http` 的 80 | `https://H:8443`、`http://H:443` |
| `https://*.example.com:8443/*` | `:8443` | 預設 port、`:9000` |
| `https://*.example.com:443/*` | **所有 port** | `http://` |

- **帳號密碼：** CC 忽略，規則與 server 兩邊都是。文件未載明，實測與 PM 裁決一致。
- **`:443` 加萬用字元 host：** CC 把明寫的預設 port 當成沒寫，所以比對所有 port，見 OQ-6。
- 使用者層與專案層的規則同樣生效（各測 `https://H/*`）。
- 規則 `https://${MH}/*` 的變數來源，實測優先序為：managed `env`、啟動環境、`:-default`、使用者層 `env`。專案層 `env` 不參與，包括其他來源都沒有值的時候。

## 設定檔損毀實測（CC 2.1.356、ommd v0.10.0-rc.5，2026-12-23）
**方法：** 隔離 HOME、斷網、假金鑰、本機 stub。使用者層有一個 stdio server `bad`，啟動時寫入標記檔；設定檔的規則為 `[{ "serverName": "bad" }]`。

| 設定檔狀態 | CC 會話（互動、`-p`） | CC `mcp list`、`get` | ommd 會話 | ommd `mcp list`、`get` |
|---|---|---|---|---|
| 正常 | 不啟動 | 不啟動 | 不啟動 | 不啟動 |
| 不存在或 `{}` | 啟動 | 啟動 | 未啟動（註 1） | 啟動 |
| managed 損毀：缺右括號、純文字、中段語法錯誤、頂層為陣列 | 結束碼 1，不啟動 | 結束碼 1，不啟動；`add`、`remove` 也是 | 未啟動（註 1） | **啟動** |
| managed 為 0 位元組 | 視為沒有設定，啟動 | — | 未啟動（註 1） | **啟動** |
| 使用者、專案或 local 檔損毀 | `-p` 印警告後**啟動**；互動先顯示「Settings Error」對話框，顯示期間不啟動 | **啟動** | 未啟動（註 1） | **啟動** |

- 註 1：v0.10.0-rc.5 沒有規則時，會話開始也不啟動 server，所以不能證明有擋。PM 實測 main 與 D-174 分支會在會話開始時啟動，並把工具列給模型。
- CC managed 損毀的訊息：`Managed settings document could not be parsed as a JSON object; none of its settings are in effect. Fix or remove it.`
- ommd 的原因（讀碼）：`denied_mcp.rs` 讀取或解析失敗時略過該檔，規則因此消失。

# 使用者故事
作為組織管理員，我想以 managed settings 精準封鎖某個 claude.ai connector（例如某個外部服務），而不誤傷掛在同一個 URL 端點上的其他 connector；若我要整個端點封鎖，我希望寫一條 URL 規則就能做到，而不是逐一列舉名稱。

# 功能需求 (FR)
- FR-115-01：`deniedMcpServers` 中的「名稱」型項目，只能隱藏名稱與之完全相符的 claude.ai connector；不得因同一 URL 相同而隱藏其他 connector。
- FR-115-02：`deniedMcpServers` 中的「URL」型項目，必須封鎖該 URL 對應的所有 connector（不論名稱），含未來新增至該 URL 的項目。
- FR-115-03：被隱藏的 connector 不得出現在 `/mcp` 清單、工具搜尋、`claude mcp list` 輸出與除錯 log 的可用伺服器清單中（與「從未設定」不可區分，除非 debug log 明示被政策隱藏）。
- FR-115-04：隱藏僅影響「可用性」，不授予任何權限；未被隱藏的 connector 仍依既有權限/信任模型運作。
- FR-115-05：managed settings 的 `deniedMcpServers` 優先序不變（managed > user > project），且本語義變更不得放寬任何既有拒絕清單的效果（安全方向：名稱型項目僅縮小範圍，URL 型項目範圍不變）。
- FR-115-06：啟動時若 `deniedMcpServers` 同時含名稱與 URL 項目，兩者都須生效；衝突（某項目同時被兩者命中）以「拒絕」為準。
- FR-115-07：`/status` 或 `/mcp` 的診斷輸出應能區分「被政策隱藏」與「不存在」，至少在 debug log 中提供。
- FR-115-08（Lead 裁決 2026-12-20，見 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-124-swe-20261881.md）：`deniedMcpServers` 是陣列，每個元素是物件，寫法對齊 CC managed settings：
  - 名稱型：`{ "serverName": "<名稱>" }`。
  - URL 型：`{ "serverUrl": "<URL 或含 * 的 URL 樣式>" }`（萬用字元見 FR-115-10）。
  - 指令型：`{ "serverCommand": ["npx", "-y", "@modelcontextprotocol/server-filesystem", "."] }`（指令與全部參數依序列出），值為非空的字串陣列（見 FR-115-11；PM 裁決 OQ-4，D-094 放寬）。
  - 每個物件只能有上述其中一個鍵。
  - 其他形狀在載入時報錯。managed、使用者、專案各層的訊息都要含該設定檔的完整路徑與元素索引（例 `deniedMcpServers[0]`），不能只寫層名；列舉可用的鍵時三個都要列。其他形狀包括：
    - 字串元素，例 `"name:example"`。
    - 三個鍵都沒有的物件，或同時有兩個以上鍵的物件。
    - `serverName`／`serverUrl` 的值不是字串。
    - `serverCommand` 的值不是非空字串陣列。
- FR-115-09（PM 裁決 2026-12-22，d125a8dc8，取代 Lead 裁決的兩種正規化）：所有 `serverUrl` 規則使用同一套比對，不分有沒有 `*`。變數展開（FR-115-12）後，規則與 server 兩邊先做相同的正規化，再依 FR-115-10 比對：
  - scheme 與 host 轉小寫；忽略 host 結尾的 FQDN 點。
  - 忽略帳號密碼部分（`user@`、`user:pass@`）。host 以最後一個 `@` 之後的部分為準。
  - 明寫的預設 port（https 443、http 80）等同沒寫，規則的 host 含 `*` 時也一樣（OQ-6）。
  - 路徑結尾的 `/` 忽略；但路徑只有 `/` 時保留，不等於沒有路徑。
  - 忽略 `#` 片段；路徑中的 `.`、`..` 先化簡。規則沒有寫查詢字串時，忽略 server 的查詢字串；有寫時須相同。（SA 依 CC 實測補充，PM 3ea00733b 採用）
- FR-115-10（PM 裁決 OQ-4，D-094；2026-12-22 改為適用所有 `serverUrl` 規則）：比對規則依 CC managed-mcp 文件「How serverUrl entries match」。
  - `*` 可出現在 scheme、host、port、path 任一段；整個 scheme 也可以是 `*`。例：`*://staging.example.com:*/*`。沒有 `*` 的段落須完全相同。
  - host 比對不分大小寫；path 分大小寫，不解碼百分號編碼。
  - port：
    - 規則寫了非預設 port：只比對該 port，不論 host 有沒有 `*`；寫 `*` 時比對所有 port。
    - 沒寫或明寫預設 port，host 是完整名稱：只比對該 scheme 的預設 port。scheme 為 `*` 時，各 scheme 比對自己的預設 port。
    - 沒寫或明寫預設 port，host 含 `*`：比對所有 port。例：`https://*.example.com:443/*` 與 `https://*.example.com/*` 相同（照 CC，OQ-6）。
  - 規則沒有 path 時，比對該 host 的所有 path。`https://host/` 有路徑，只比對根路徑。
  - 結尾 `/` 的忽略不改變 `*` 的意思：`https://host/api/*` 比對 `/api/` 與 `/api/v2`，不比對 `/api`。
  - 萬用字元是 CC 寫法，不算 NFR-115-02 所禁止的模糊推斷。
- FR-115-11（PM 裁決 OQ-4，D-094，v0.10.0）：`serverCommand` 以完整指令陣列精確比對 stdio server。
  - 比對範圍是設定中的指令加參數，所有元素依序逐一相同才算命中；少一個或多一個參數都不命中。
  - 不比對 `env`。
- FR-115-12（PM 裁決 OQ-5，併入 D-094）：`serverCommand` 與 `serverUrl` 的值在比對前先展開 `${VAR}` 與 `${VAR:-default}`。規則依 CC managed-mcp 文件「Environment variables in serverCommand and serverUrl entries」。
  - 政策項目與 server 設定值兩邊都要展開：
    - **server 設定值**：使用 REQ-299 的展開結果，與實際連線相同（FR-299-06）。遠端 `url` 中的憑證類變數因此以空值比對。
    - **政策項目**：從「釘選環境」展開，也就是 ommd 啟動時的環境，加上 managed settings 的 `env`；同名時 managed 優先。使用者層只能依下方規則補值，不能覆寫已有的值或 `:-default`；專案層完全不參與。
  - `deniedMcpServers` 的補值規則：
    - 變數在啟動環境沒有值，也沒有 `:-default` 時，改從 repo 外的設定檔（使用者層、managed 層）的 `env` 補值，managed 優先。專案層有值也不採用。這只會讓項目比對到更多 server，不會讓它變窄。
    - 展開後即使改變了 URL 的 scheme、host 或 path 範圍，這個項目仍然生效。REQ-295 FR-295-06 的失效規定只適用白名單；黑名單不檢查變數值，一律以展開後的文字比對，視同直接寫在規則中（CC 2.1.357 實測，REQ-295）。值為 `*` 或空字串時，`https://${V}/*` 會擋下所有 `https` 主機。
  - 範例：項目寫成 `["${HOME}/bin/server"]`，`.mcp.json` 的 server 寫同一個參照或寫展開後的路徑，兩者都命中。
  - 語法、未設與空字串的處理兩邊都依 REQ-299 FR-299-02：未設且沒有預設值時保留原文，不換成空字串；空字串算已設定，不用預設值。（CC 2.1.355 實測，REQ-299 C50、C51）
  - 政策項目的 `serverUrl` 引用 REQ-299 FR-299-05 的憑證類變數時，以實際值與空值各比對一次，任一符合就命中（REQ-299 C53）。`serverCommand` 只用實際值。
  - `serverName` 不展開。
- FR-115-13（PM 裁決 2026-12-23，D-179）：設定檔損毀時不啟動 MCP server。
  - **條件：** 任一會提供 `deniedMcpServers` 的設定檔（managed、使用者、專案、local、`OMMD_SETTINGS_FILE` 等本次會載入的檔）存在，但無法讀取或解析。判定與權限的 fail-closed 共用同一套，所以 0 位元組與頂層不是物件也算損毀。因設定來源選取而不載入的檔不算；managed 檔一律算。
  - **會話：** 本次不啟動也不連線任何 MCP server，不論來源（使用者層、`.mcp.json`、`--mcp-config`、外掛、代理），MCP 工具不列給模型。一般與 safe mode、互動與 `-p` 相同。會話中的重新連線也不得啟動；修好檔案後重新啟動 ommd 才恢復。
  - **警告：** 每次執行只警告一次，寫明每個損毀檔的絕對路徑與「MCP 伺服器未啟動」。`-p` 印到 stderr，stdout 不變。其餘功能照既有 fail-closed。
  - **`ommd mcp list`、`get`：** 照常列出設定，但不啟動程式、不連線；狀態顯示「未檢查」，並說明原因與檔案路徑，結束碼 0。規則無法讀取時，清單可能含被禁止的 server。
  - **其他子命令：** `add`、`remove` 等只改設定的子命令不受影響。會連線的子命令（例 `mcp login`）不連線，報錯並指出檔案，結束碼 1。
  - **不適用：** 檔案不存在或內容為 `{}` 時行為不變。JSON 有效但 `deniedMcpServers` 形狀錯誤時依 FR-115-08。
  - **與 CC 的已知差異：** managed 檔損毀時 CC 整個拒絕啟動，ommd 可啟動但沒有 MCP；managed 檔為 0 位元組，或使用者、專案、local 檔損毀時，CC 仍啟動 server，ommd 不啟動。理由：ommd 的權限已採 fail-closed，略過損毀的檔會使其中的禁止規則消失。
  - **PM 修訂（2027-01-01）：** **managed** 檔損毀（含 0 位元組、頂層非物件、無法讀取）一律**中止啟動**（REQ-164 FR-164-10），取代上列與 AC-115-12／15／16 中 managed 損毀時「可啟動但沒有 MCP」的部分。使用者、專案、local 檔損毀仍依本條。

# 非功能需求
- NFR-115-01：隱藏動作不得發起對 connector 端點的額外網路請求（純本地過濾）。
- NFR-115-02：規則比對為精確比對：名稱比對名稱、URL 依 FR-115-09、FR-115-10 比對、指令比對完整陣列。不做模糊或子網域推斷；唯一例外是 `serverUrl` 中明寫的 `*` 萬用字元（FR-115-10）。
- NFR-115-03：變更 `deniedMcpServers` 後無需重啟即依一般 settings 熱重載行為生效（或明示需重啟）。

# 驗收條件（可測試）
**共同要求：** 每個案例都先在沒有規則時執行，確認所有用到的 server 都列得出來，再套用規則比對。除另有說明外，規則放在 managed settings，以 `ommd mcp list` 判定。
- AC-115-01：名稱型。
  - 設定 `"deniedMcpServers": [{ "serverName": "example" }]`。
  - 名稱為 `example` 的 server 不出現；同 URL 下名稱為 `example2` 的 server 仍然出現。
- AC-115-02：URL 型。
  - 設定 `"deniedMcpServers": [{ "serverUrl": "https://<host>/mcp" }]`。
  - 該 URL 下所有名稱的 server 都不出現。
  - 正規化：規則寫成 `HTTPS://<HOST>/mcp/` 時效果相同；`https://<host>/mcp2`、`/mcp/v2`、`/MCP` 不受影響。
  - 其餘正規化見 AC-115-10。
- AC-115-03：設定 `"deniedMcpServers": [{ "serverName": "example" }, { "serverUrl": "https://<host2>/mcp" }]`，兩者都生效：名稱為 `example` 的 server 與 `https://<host2>/mcp` 下的所有 server 都不出現。
- AC-115-06：形狀錯誤。
  - 設定 `"deniedMcpServers": ["name:example"]`（字串元素）或 `[{ "foo": "x" }]` 時，載入報錯。
  - 錯誤訊息含設定檔完整路徑與元素索引（例 `deniedMcpServers[0]`）。
  - managed、使用者、專案三層各測一次，訊息都顯示出錯的那個檔案；使用者層有兩個候選檔（`~/.claude/settings.json`、`~/.ommd/settings.json`）時各測一次，要能分辨。
  - 列舉可用鍵的訊息含 `serverName`、`serverUrl`、`serverCommand` 三者。
  - 對照：拿掉該項目後，同一個檔案正常載入，`mcp list` 列得出 server。
  - D-094 後補驗：`[{ "serverCommand": [] }]`、`[{ "serverCommand": "npx" }]`、`[{ "serverName": "a", "serverUrl": "https://h/mcp" }]` 也都載入報錯。
  - D-094 後補驗：`[{ "serverCommand": ["node", "server.js"] }]` 正常載入，不報錯。
- AC-115-07（FR-115-10，D-094）：`serverUrl` 萬用字元。
  - 設定 `[{ "serverUrl": "https://*.untrusted.example.com/*" }]`：
    - `https://a.untrusted.example.com/mcp` 與 `https://a.untrusted.example.com:8443/mcp` 都不出現（host 含 `*` 時比對所有 port）。
    - `https://untrusted.example.com.evil.com/mcp` 仍然出現。
  - 設定 `[{ "serverUrl": "https://staging.example.com/*" }]`：
    - `https://staging.example.com/api` 不出現。
    - `https://staging.example.com:8443/api` 仍然出現（完整 host 只比對預設 port）。
  - 設定 `[{ "serverUrl": "*://staging.example.com:*/*" }]`：上述兩個 staging server 都不出現。
  - host 大小寫：`https://Staging.Example.com/*` 與小寫寫法效果相同。
- AC-115-08（FR-115-11，D-094）：`serverCommand` 精確比對。
  - 設定 `[{ "serverCommand": ["npx", "-y", "@modelcontextprotocol/server-filesystem", "."] }]`：
    - 以完全相同指令啟動的 stdio server 不出現。
    - 缺少 `-y`，或多一個 `--flag` 的 server 仍然出現。
    - 指令相同、`env` 不同的 server 不出現（`env` 不比對）。
- AC-115-09（FR-115-12，D-094）：變數展開。
  - managed 設定 `[{ "serverCommand": ["${HOME}/bin/server"] }]`：
    - `.mcp.json` 有 server A 指令為 `["${HOME}/bin/server"]`、server B 指令為 `["<HOME 的實際路徑>/bin/server"]`，兩者都不出現。
  - managed 設定 `[{ "serverUrl": "https://${MCP_HOST:-blocked.example.com}/*" }]`，啟動環境未設 `MCP_HOST`：
    - `https://blocked.example.com/api` 不出現。
  - 啟動環境設 `MCP_HOST=a.example.com`，同時在專案層 `.claude/settings.json` 的 `env` 設 `MCP_HOST=b.example.com`：
    - 政策項目展開為 `a.example.com`；`https://a.example.com/api` 不出現，`https://b.example.com/api` 仍然出現（專案層不能改變政策項目）。
  - `{ "serverName": "${X}" }` 只比對名稱字面值 `${X}`。
- AC-115-10（FR-115-09、FR-115-10）：不含 `*` 與含 `*` 的規則共用比對。`H` 為 `staging.example.com`。
  - 規則 `https://H/*` 與 `https://H/api` 各跑一次：`https://H/api`、`https://H:443/api`、`https://H./api`、`https://x@H/api`、`https://x:y@H/api`、`https://H/api?x=1` 都不出現；`https://H:8443/api`、`http://H/api`、`https://H@ok.test/api` 仍然出現。
  - 規則 `https://z@H/api`、`https://H:443/api`、`https://H./api` → 結果與 `https://H/api` 相同。
  - 規則 `https://H` → `https://H`、`https://H/api`、`https://H/api/v2` 都不出現，`https://H:8443/api` 仍然出現。
  - 規則 `https://H/` → `https://H`、`https://H/` 不出現，`https://H/api` 仍然出現。
  - 規則 `https://H/api` → `https://H/x/../api`、`https://H/api#f` 不出現。規則 `https://H/api?x=1` → `/api?x=1` 不出現，`/api`、`/api?x=2` 仍然出現。
  - 規則 `https://H/api/*` → `/api/v2` 不出現，`/api` 仍然出現。
  - 規則 `https://*.example.com:8443/*` → `https://a.example.com:8443/api` 不出現；`https://a.example.com/api`、`https://a.example.com:9000/api` 仍然出現。
  - 規則 `https://*.example.com:443/*`（OQ-6）→ `https://a.example.com/api`、`https://a.example.com:443/api`、`https://a.example.com:8443/api` 都不出現；`http://a.example.com/api`、`https://ok.test/api` 仍然出現。
  - 規則 `*://H/*` → `https://H/api`、`http://H/api` 不出現；`http://H:443/api` 仍然出現。
- AC-115-11（FR-115-12）：政策項目的變數來源。server 為 `https://a.example.com/api`、`https://b.example.com/api`、`https://ok.test/api`；`ok.test` 每次都要列出。除非寫明，啟動環境沒有 `MCP_HOST`。

  | 規則 | `MCP_HOST` 的值 | 不出現的 server |
  |---|---|---|
  | `https://${MCP_HOST:-zz.test}/*` | managed `env`＝a | a |
  | `https://${MCP_HOST}/*` | 啟動環境＝b，managed `env`＝a | a |
  | `https://${MCP_HOST}/*` | 使用者層 `env`＝a | a |
  | `https://${MCP_HOST}/*` | 啟動環境＝b，使用者層 `env`＝a | b |
  | `https://${MCP_HOST:-b.example.com}/*` | 使用者層 `env`＝a | b |
  | `https://${MCP_HOST}/*` | managed `env`＝b，使用者層 `env`＝a | b |
  | `https://${MCP_HOST}/*` | 專案層 `env`＝a | 無，三個都列出 |
  | `https://${MCP_HOST}/*` | 使用者層 `env`＝b，專案層 `env`＝a | b |

  - 表中的 a、b 代表 `a.example.com`、`b.example.com`。第 1、3、7 列另以 `ommd -p` 由模型列出 MCP server，結果相同。
  - `serverCommand` 使用同一個變數來源：規則 `["${TOOL_DIR}/server"]`，值只在 managed `env`、只在使用者層 `env` 各測一次 → 指令為展開後路徑的 stdio server 不出現；只在專案層 `env` → 仍然出現。
- AC-115-12（FR-115-13，D-179）：會話。
  - server `bad`、`ok` 啟動時各寫入標記檔；規則為 `[{ "serverName": "bad" }]`。
  - 對照：設定檔正常 → 只有 `ok` 啟動，工具列給模型；檔案不存在或為 `{}` → 兩者都啟動。
  - managed 檔依序為缺右括號、`not json at all`、中段語法錯誤、0 位元組、`[]`、權限 000（非 root 執行）→ 兩者都沒有啟動，送給模型的工具清單沒有 MCP 工具。
  - 每種內容以 `-p` 執行；缺右括號另以互動、safe mode `-p`、safe mode 互動各執行一次，結果相同。
- AC-115-13（各層）：缺右括號的內容分別放在使用者層、專案層、local、`OMMD_SETTINGS_FILE`，managed 檔正常 → 結果同 AC-115-12。
- AC-115-14（server 來源）：managed 檔缺右括號，server 分別來自使用者層、已核准的 `.mcp.json`、`--mcp-config`、外掛 → 都沒有啟動。
- AC-115-15（警告）：managed 與專案檔同時損毀，執行 `-p --output-format json` → stderr 的 MCP 警告只出現一次，含兩個檔的絕對路徑與「MCP 伺服器未啟動」；stdout 是有效 JSON。
- AC-115-16（子命令）：managed 與使用者檔各損毀一次。
  - `mcp list`、`mcp get bad` → 標記檔不存在，遠端 server 的 stub 沒有收到請求；輸出含「未檢查」與檔案路徑，結束碼 0。
  - `mcp add`、`mcp remove` → 成功，設定已改變，沒有啟動 server。`mcp login <遠端 server>` → 結束碼 1，stub 沒有收到請求。
- AC-115-17（修復）：修好 AC-115-12 的檔案後重新執行 → `ok` 啟動，`bad` 沒有啟動，沒有警告。
- AC-115-18（FR-115-12，改變範圍的值仍生效）：`V` 設在啟動環境，`https://ok.test/api` 作為對照。
  - `https://${V}/*`，`V` 為 `a.test:8443`、`127.0.0.1:8080`、`a.test/x`、`u@a.test` → 分別擋下 `https://a.test:8443/z`、`https://127.0.0.1:8080/z`、`https://a.test/x/z`、`https://a.test/z`，`ok.test` 仍出現。`V` 為 `*`、空字串 → 包含 `ok.test` 都不出現。
  - `${V}`，`V` 為 `https://a.test/mcp`；`https://a.test/x/${V}`，`V` 為 `../mcp` → `https://a.test/mcp` 不出現，`ok.test` 仍出現。
- AC-115-04：移除名稱型項目後，對應 connector 重新出現（熱重載或重啟後）。
- AC-115-05：project settings 的 `deniedMcpServers` 不得覆寫 managed settings 的同名設定。

# 相依
- REQ-005-mcp（MCP 連線與管理）
- REQ-011-config-layers（settings 層級與優先序）
- REQ-052-strict-mcp-config（strict-mcp-config 旗標互動）
- REQ-066-mcp-subcommand（`claude mcp list` 輸出）

# 建議里程碑
M2 — 安全政策面設定；隨 MCP 設定系統一併交付。

# 開放問題
- changelog 未說明「名稱型」的確切鍵格式（是否為 `"name:xxx"` 前綴、或裸名稱、或與 URL 同陣列的字串型別區分規則）；實作前需對照官方 settings 文件或實測確認。
  - **已裁決（Lead 2026-12-20）：** 物件型 `{ "serverName" }`／`{ "serverUrl" }`，見 FR-115-08。
- URL 正規化規則（尾斜線、預設埠、大小寫）未述明。
  - **已裁決（Lead）：** 只把 scheme 與 host 轉小寫、去掉結尾 `/`，其餘精確比對。
  - **已改（PM 2026-12-22，d125a8dc8）：** 所有規則共用一套比對，見 FR-115-09、FR-115-10。
- 被隱藏項目在 telemetry 中是否計數，未述明。
  - **已裁決（Lead）：** 不計數，本專案沒有對應的遙測。
- OQ-4（PM，2026-12-20 SA 對照官方文件新增）：CC managed-mcp 文件與 Lead 裁決的範圍有兩處差異。
  - 差異一：CC 的 `deniedMcpServers` 還接受 `{ "serverCommand": ["python", "/usr/local/bin/unapproved-server.py"] }`（文件原例；stdio server 依指令精確比對）。
  - 差異二：CC 的 `serverUrl` 支援 `*` 萬用字元，原文例 `{ "serverUrl": "https://*.untrusted.example.com/*" }`。
  - 來源：https://code.claude.com/docs/en/managed-mcp「Policy-based control with allowlists and denylists」，2026-12-20 讀取。
  - 本次只依 Lead 裁決修訂，沒有把這兩項加進 FR；SA-124 已依裁決實作並 PASS。
  - 是否補齊（另立任務），或列為 moda 例外，請 PM 裁決。
  - SA 建議另立任務補齊：對標 CC，且萬用字元屬於 CC 寫法，不算模糊推斷。
  - **PM 裁決（2026-12-20）：** 對標 CC，`serverCommand` 與 `serverUrl` 萬用字元另立 D-094（v0.10.0）。萬用字元是 CC 寫法，不算 NFR-115-02 的模糊推斷。SA-124 的驗收結果不回頭改。
    - 已寫入：FR-115-08 放寬形狀清單；新增 FR-115-10、FR-115-11；NFR-115-02 加例外；新增 AC-115-07、AC-115-08；AC-115-06 補驗項。
- OQ-5（PM，2026-12-20 新增，非阻擋）：CC 在比對前，會先展開 `serverCommand`／`serverUrl` 中的 `${VAR}` 與 `${VAR:-default}`（政策項目從釘選的環境展開，v2.1.219 起）。D-094 範圍沒有包含這一點，是否一併納入請 PM 裁決。SA 建議列入 D-094 的後續項，不擋 v0.10.0。
  - **PM 裁決（2026-12-20，afc8b2cc1 後）：** `${VAR}` 展開併入 D-094。已寫入 FR-115-12、AC-115-09。

- OQ-6（**已裁決**，2026-12-22 新增）：規則 `https://*.example.com:443/*` 要比對哪些 port？
  - PM 原裁決「指定 port 時只比對該 port」；CC 2.1.355 實測比對**所有 port**，因為明寫的預設 port 被當成沒寫。官方文件沒有寫到這個組合。非預設 port（例 `:8443`）兩者一致。
  - **PM 裁決（2026-12-22，3ea00733b，更正原裁決）：** 照 CC，明寫預設 port 等同沒寫，比對所有 port。已寫入 FR-115-09、FR-115-10、AC-115-10。

# 變更紀錄
- 2026-12-24：FR-115-12 寫明黑名單不套用 REQ-295 FR-295-06 的失效規定，新增 AC-115-18（SA-316，lead 要求；CC 2.1.357 實測）。
- 2026-12-05：初版，依 CC 2.1.330 changelog 撰寫。
- 2026-12-20：依 Lead 裁決（/home/ubuntu/Workspace/oh-my-moda/handoff/SA-124-swe-20261881.md）修訂（SA-124 PASS 後 PM 派工）。
  - 新增 FR-115-08（物件型 `serverName`／`serverUrl`，其他形狀載入報錯）與 FR-115-09（URL 正規化）。
  - AC-115-01～03 改用物件寫法，新增 AC-115-06（形狀錯誤）。
  - 三項舊開放問題標為已裁決。
  - 新增 OQ-4：CC 的 `serverCommand` 與 `serverUrl` 萬用字元，待 PM 裁決。
- 2026-12-20：PM 採用 de7020ba8／089e76cde，並裁決 OQ-4。
  - 依 D-094 放寬 FR-115-08 的形狀清單。
  - 新增 FR-115-10（`serverUrl` 萬用字元）、FR-115-11（`serverCommand`）。
  - 新增 AC-115-07／08，AC-115-06 補驗項；NFR-115-02 加例外。
  - 新增 OQ-5（環境變數展開）。
- 2026-12-20：PM 裁決 OQ-5，`${VAR}` 展開併入 D-094；新增 FR-115-12 與 AC-115-09。
- 2026-12-22：依 PM d125a8dc8（D-094 驗收 FAIL）修訂。
  - FR-115-09 改為所有 `serverUrl` 規則共用一套正規化與比對，忽略帳號密碼；FR-115-10 補 port 規則；NFR-115-02 同步。
  - FR-115-08、AC-115-06：錯誤訊息須含設定檔完整路徑，涵蓋三層。
  - FR-115-12 寫明變數來源的優先序；新增 AC-115-10、AC-115-11 與無規則對照的共同要求。
  - 新增 CC 2.1.355 實測表；依實測補查詢字串、片段、`..` 與 `https://host/` 的規則；新增 OQ-6。
- 2026-12-22：PM 採用 87118757a 並裁決 OQ-6（3ea00733b）：host 含 `*` 且明寫預設 port 時比對所有 port；FR-115-09、FR-115-10、AC-115-10 同步。
- 2026-12-23：FR-115-12 的展開語法與伺服器端的值改依 REQ-299（D-151）：未設的變數保留原文、空字串算已設定、憑證類變數的比對；驗收見 AC-299-15（PM 2026-12-23 採用）。
- 2026-12-23：依 PM 派工（/home/ubuntu/Workspace/oh-my-moda/handoff/SA-335-D-179-spec-sa.md ）新增 FR-115-13、AC-115-12～17（D-179：設定檔損毀時不啟動 MCP server）與 CC、ommd 實測表。
