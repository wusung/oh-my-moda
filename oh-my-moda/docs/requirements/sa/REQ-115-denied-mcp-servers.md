# 功能描述
`deniedMcpServers` 設定項的語義修正：以「名稱」列出的拒絕項目，現在只隱藏該名稱對應的 claude.ai connector，而不再波及同一 URL 下的其他 connector；若要封鎖同一 URL 底下的所有 connector，必須改為拒絕該 URL 本身。

# Claude Code 行為（含來源）
- Claude Code 2.1.330（2026-11-20）changelog，原文：
  - "Changed `deniedMcpServers` name entries to hide only the named claude.ai connector, not others at its URL; to block them all, deny its exact URL"
- 來源：`https://code.claude.com/docs/en/changelog`（2026-12-05 取得）。本行為針對 claude.ai connector（Claude.ai 內建連接器）與自訂 MCP server 的 URL 匹配。
- 既有 MCP 設定層級見 REQ-005-mcp、REQ-011-config-layers、REQ-052-strict-mcp-config。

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
  - 其他形狀在載入時報錯，錯誤要能定位到設定檔與元素位置。其他形狀包括：
    - 字串元素，例 `"name:example"`。
    - 三個鍵都沒有的物件，或同時有兩個以上鍵的物件。
    - `serverName`／`serverUrl` 的值不是字串。
    - `serverCommand` 的值不是非空字串陣列。
- FR-115-09（Lead 裁決）：URL 比對前只做兩種正規化：scheme 與 host 轉小寫、去掉結尾的 `/`。不含 `*` 的部分精確比對，不做子網域或模糊推斷（NFR-115-02）。
- FR-115-10（PM 裁決 OQ-4，D-094，v0.10.0）：`serverUrl` 支援 `*` 萬用字元，規則依 CC managed-mcp 文件「How serverUrl entries match」。
  - `*` 可出現在 scheme、host、port、path 任一段；整個 scheme 也可以是 `*`。例：`*://staging.example.com:*/*`。
  - host 比對不分大小寫，忽略結尾的 FQDN 點；path 分大小寫。
  - 沒寫 port 時：
    - host 寫成完整名稱：只比對該 scheme 的預設 port（https 443、http 80）。
    - host 含 `*`：比對所有 port。
  - 樣式沒有 path 時，比對該 host 的所有 path。
  - 萬用字元是 CC 寫法，不算 NFR-115-02 所禁止的模糊推斷。
- FR-115-11（PM 裁決 OQ-4，D-094，v0.10.0）：`serverCommand` 以完整指令陣列精確比對 stdio server。
  - 比對範圍是設定中的指令加參數，所有元素依序逐一相同才算命中；少一個或多一個參數都不命中。
  - 不比對 `env`。
- FR-115-12（PM 裁決 OQ-5，併入 D-094）：`serverCommand` 與 `serverUrl` 的值在比對前先展開 `${VAR}` 與 `${VAR:-default}`。規則依 CC managed-mcp 文件「Environment variables in serverCommand and serverUrl entries」。
  - 政策項目與 server 設定值兩邊都要展開：
    - **server 設定值**：從當下的行程環境展開，與 `.mcp.json` 其他欄位相同。
    - **政策項目**：從「釘選環境」展開，也就是 ommd 啟動時的環境，加上 managed settings 的 `env`。專案層或使用者層 settings 設的變數，不能改變政策項目的意思。
  - `deniedMcpServers` 的補值規則：
    - 變數在啟動環境沒有值，也沒有 `:-default` 時，改從 repo 外的設定檔（使用者層、managed 層）的 `env` 補值。這只會讓項目比對到更多 server，不會讓它變窄。
    - 展開後即使改變了 URL 的 scheme、host 或 path 範圍，這個項目仍然生效。
  - 範例：項目寫成 `["${HOME}/bin/server"]`，`.mcp.json` 的 server 寫同一個參照或寫展開後的路徑，兩者都命中。
  - `serverName` 不展開。

# 非功能需求
- NFR-115-01：隱藏動作不得發起對 connector 端點的額外網路請求（純本地過濾）。
- NFR-115-02：規則比對為精確比對：名稱比對名稱、URL 比對正規化後的 URL、指令比對完整陣列。不做模糊或子網域推斷；唯一例外是 `serverUrl` 中明寫的 `*` 萬用字元（FR-115-10）。
- NFR-115-03：變更 `deniedMcpServers` 後無需重啟即依一般 settings 熱重載行為生效（或明示需重啟）。

# 驗收條件（可測試）
- AC-115-01：名稱型。
  - 設定 `"deniedMcpServers": [{ "serverName": "example" }]`。
  - 名稱為 `example` 的 server 不出現；同 URL 下名稱為 `example2` 的 server 仍然出現。
- AC-115-02：URL 型。
  - 設定 `"deniedMcpServers": [{ "serverUrl": "https://<host>/mcp" }]`。
  - 該 URL 下所有名稱的 server 都不出現。
  - 正規化：寫成 `HTTPS://<HOST>/mcp/` 時效果相同；`https://<host>/mcp2` 不受影響（精確比對）。
- AC-115-03：設定 `"deniedMcpServers": [{ "serverName": "example" }, { "serverUrl": "https://<host2>/mcp" }]`，兩者都生效：名稱為 `example` 的 server 與 `https://<host2>/mcp` 下的所有 server 都不出現。
- AC-115-06：形狀錯誤。
  - 設定 `"deniedMcpServers": ["name:example"]`（字串元素）或 `[{ "foo": "x" }]` 時，載入報錯。
  - 錯誤訊息含設定檔路徑與元素索引（例 `deniedMcpServers[0]`）。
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
  - **已裁決（Lead）：** 只把 scheme 與 host 轉小寫、去掉結尾 `/`，其餘精確比對，見 FR-115-09。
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

# 變更紀錄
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
