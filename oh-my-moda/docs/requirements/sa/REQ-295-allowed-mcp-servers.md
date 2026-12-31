# REQ-295：MCP 伺服器白名單（`allowedMcpServers`、`allowManagedMcpServersOnly`）

**狀態：** 已採用（PM 2026-12-22，SA-316）。ommd 自訂值已核准。

# 功能說明

以白名單限制可以載入的 MCP 伺服器。REQ-115 已規範黑名單 `deniedMcpServers`；本 REQ 補上白名單，兩者共用項目格式與比對規則。

# 現況

`crates/oh-my-moda-config/src/denied_mcp.rs` 只處理 `deniedMcpServers`。全部原始碼與 REQ 都沒有 `allowedMcpServers`；`allowManagedMcpServersOnly` 只在 REQ-165 被提到。因此設定白名單目前沒有任何效果，也沒有提示。

# Claude Code 行為（來源）

官方文件（2026-12-22 擷取）：managed-mcp「Policy-based control with allowlists and denylists」、settings-reference `allowedMcpServers`。

- 未設定：不限制。空陣列：全部封鎖。有項目：只允許符合的伺服器。
- 各層設定檔的項目合併成一份。managed 設定 `allowManagedMcpServersOnly: true` 時，只採用 managed 的白名單；黑名單仍合併各層。
- 黑名單先檢查，優先於白名單。
- 白名單的比對依伺服器類型：

  | 類型 | 允許條件 |
  |---|---|
  | 遠端 | 符合 `serverUrl`。白名單沒有任何 `serverUrl` 項目時，才看 `serverName` |
  | stdio | 符合 `serverCommand`。白名單沒有任何 `serverCommand` 項目時，才看 `serverName` |

- 白名單的 `serverName` 只能含英數字、`-`、`_`；例外：外掛伺服器可寫 `plugin:<外掛>:<伺服器>`（REQ-333 FR-333-09；PM 2027-01-01，FR-295-01 同）。名稱由使用者自訂，不能當作安全控制。
- 變數展開使用啟動時的環境與 managed 的 `env`。展開後會改變 URL 的 scheme、host 或 path 範圍時，忽略該項目（黑名單則仍生效）。
- `--mcp-config` 與 `--strict-mcp-config` 都不能繞過白名單。
- 使用者在 `/mcp` 重新連線或重新啟用伺服器時，再檢查一次。

## 變數值與比對的實測（CC 2.1.357，2026-12-24）

隔離 HOME、斷網、`claude mcp list`，使用者層設定白名單，變數設在啟動環境。213 組規則與變數值，每種各測：白名單用變數、白名單寫字面值、黑名單用變數。完整輸出在 `/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/req295/`（`m1.txt`～`m6.txt`）。

| 項目 | 結果 |
|---|---|
| 改變 URL 分段的值 | 白名單項目無效；同內容直接寫在規則中則有效 |
| 環境值與預設值 | 只檢查環境值；預設值視同字面值 |
| `host:port` 放在 host 位置 | 主機名稱與 `[IPv6]` 有效；IPv4 無效（`127.0.0.1:8080`、`10.0.0.5:3000`），原因不明 |
| 整個 URL 放在變數 | 無效 |
| 無效的 `serverUrl` 項目加上 `serverName` | 遠端伺服器封鎖，不退回名稱 |
| 黑名單 | 上述的值全部照展開結果比對，沒有失效；`*`、空字串會擋下所有 `https` 主機 |
| 路徑結尾的 `/`、查詢字串 | 黑名單忽略，白名單不忽略 |
| `serverCommand` 的變數未設 | 保留原文，只放行同樣寫 `${N}` 的伺服器；ommd 仍依 FR-295-06 忽略該項目（較嚴） |

未測：managed 的 `env` 提供的值（文件載明與啟動環境同一來源）。

# 使用者故事

作為組織管理員，我想列出核准的 MCP 伺服器，讓使用者無法載入清單以外的伺服器。

# 功能需求 (FR)

- FR-295-01：支援 `allowedMcpServers`。項目格式依 REQ-115 FR-115-08，另限制 `serverName` 只能含英數字、`-`、`_`。
- FR-295-02：未設定時不限制；任一有效來源設定了白名單（包含空陣列）就啟用檢查，各來源的項目取聯集。
- FR-295-03：managed 設定 `allowManagedMcpServersOnly: true` 時，忽略其他層的 `allowedMcpServers`。該鍵寫在非 managed 層時不生效，並在 debug log 記錄。managed 只設此鍵而沒有白名單時，視為未設定白名單，並在 debug log 註明目前不限制伺服器（官方未載明，ommd 自訂）。
- FR-295-04：先檢查黑名單，再檢查白名單，兩者都通過才載入。
- FR-295-05：依伺服器類型比對，規則如上表。`serverUrl`、`serverCommand` 的比對依 REQ-115 FR-115-09～11，但白名單的 `serverUrl` 有兩點較嚴（照 CC 2.1.357 實測，PM 2026-12-24 核可）：
  - 路徑結尾的 `/` 不忽略：`https://a.test/mcp` 不放行 `https://a.test/mcp/`，反之亦然。
  - 查詢字串不忽略：`https://a.test/mcp` 不放行 `https://a.test/mcp?x=1`。
  - 規則以 `*` 結尾涵蓋到，或規則沒有路徑時，照常放行。其餘正規化（帳號密碼、`#` 片段、預設 port、`..`）與黑名單相同。
- FR-295-06：變數展開依 REQ-115 FR-115-12 的釘選環境，但不從其他設定檔補值。變數沒有值也沒有預設值，或展開後改變 URL 的 scheme、host、path 範圍時，忽略該項目。白名單因此沒有有效項目時，仍視為已設定，也就是全部封鎖。
  - **判定原則（照 CC 實測）**：變數值只能填滿它所在的那一段，不能新增、結束或跨越 URL 的分段，也不能帶入萬用字元。以 URL 正規化後的結果判斷，`\` 視同 `/`，值中的 Tab、換行先去除再檢查路徑分段。不是固定的字元白名單。
  - **只檢查來自環境的值**（啟動環境與 managed 的 `env`）。`:-` 後的預設值由規則作者寫在規則裡，視同字面值，不檢查，例如 `${N:-*.test}`、`${N:-https://a.test}/*` 有效。變數有值時檢查該值，不改用預設值。
  - **依位置**：一個項目有多個變數時逐一檢查，任一無效則整個項目無效。

    | 變數位置 | 有效的值 | 無效的值 |
    |---|---|---|
    | 任何位置 | — | 含 `*`、`#`、`?`（含 `%2A`） |
    | scheme，例如 `${V}://a.test/*` | `https`、`HTTPS`、`http` | 含 `:`、`/`、空白 |
    | 整個 host，例如 `https://${V}/*` | 主機名稱、IPv4、`[::1]`；**主機名稱或 `[IPv6]` 加 port**，例如 `localhost:8080`、`a.test:443`、`[::1]:8080` | 空字串；含 `/`、`\`、`@`、空白或控制字元；IPv4 加 port（`127.0.0.1:8080`）；超出範圍或重複的 port |
    | host 的一部分，例如 `https://${V}.test/*`、`https://*.${V}/*` | `a`、`z.a`；`*.${V}` 可為 `a.test:8443` | 同上 |
    | port，例如 `http://127.0.0.1:${V}/*` | 數字 | 空字串、非數字、含其他分段（`8443/x`、`80@b.test`） |
    | host 或 port 之後、`/` 之前，例如 `https://a.test${V}` | 空字串 | `/mcp`、`:8443` |
    | path，例如 `https://a.test/${V}` | 一段或多段路徑：`mcp`、`x/mcp`、`mcp/`、空字串；可含 `:`、`@`、`&`、空白與 `%2F` | 使任何一段成為 `.` 或 `..`，包括 `%2e`、`..\mcp`，以及與前後文字合併後才成為 `..` |
    | 查詢字串，例如 `?k=${V}` | 可含 `/`、`:`、`@`、`&` | 依第一列 |
    | 整個 URL 或 scheme 加 host，例如 `${V}`、`${V}/*` | — | 一律無效（`https://a.test/mcp` 也無效） |

  - IPv4 與 port 要用變數時，把 port 寫在規則裡：`http://${V}:8080/*`，或兩者分開。
  - **無效的項目仍算「白名單有這一類項目」**（照 CC 實測）：清單有無效的 `serverUrl` 項目時，遠端伺服器不退回比對 `serverName`；變數未設的 `serverCommand` 項目對 stdio 伺服器也一樣。其他有效的項目照常比對。
  - 忽略項目時在 debug log 記錄項目索引、變數名稱與原因，不記錄變數值（ommd 自訂）。
  - `serverCommand` 的變數值沒有上述限制，展開後逐一精確比對。
  - 黑名單不套用本條的失效規定，見 REQ-115 FR-115-12。
- FR-295-07：檢查適用於所有來源：使用者與專案設定、`.mcp.json`、`--mcp-config`、plugin。專案伺服器已核准（D-052）不能取代白名單。
- FR-295-08：被封鎖的伺服器不得啟動行程或發出連線，工具也不得註冊。可見性與診斷依 REQ-115 FR-115-03、07，原因寫「不在 allowedMcpServers」。
- FR-295-09：`ommd mcp add`、`add-json` 新增不符合白名單的伺服器時，報錯，結束碼 1，不寫入設定檔（官方只說明清單限制可新增的伺服器，訊息與結束碼為 ommd 自訂）。
- FR-295-10：項目格式錯誤時，載入失敗並指出檔案與位置，同 REQ-115 FR-115-08。不得因格式錯誤而當成未設定白名單。
- FR-295-11：資料夾未確切受信任（REQ-293）時，忽略專案層的 `allowedMcpServers`（ommd 自訂）。理由：白名單採聯集，否則未信任的專案檔可以放寬使用者的限制。

# 非功能需求 (NFR)

- NFR-295-01：檢查只在本機進行，不發出網路請求。
- NFR-295-02：未設定白名單時，行為與現行版本完全相同。

# 驗收條件（可測試）

以 stdio 標記檔腳本與本機 HTTP stub 驗證；「封鎖」指標記檔不存在、stub 沒有收到請求、工具沒有註冊。

- AC-295-01：未設定 → 兩種伺服器都載入。設定 `[]` → 兩種都封鎖。
- AC-295-02：只有 `{"serverCommand": ["sh", "a.sh"]}` → 該命令載入；多一個參數的封鎖；HTTP 伺服器封鎖。
- AC-295-03：白名單含一筆 `serverCommand` 與 `{"serverName": "x"}`，名為 `x` 但命令不同的 stdio 伺服器 → 封鎖；名為 `x` 的 HTTP 伺服器 → 載入。
- AC-295-04：同一伺服器同時符合白名單與黑名單 → 封鎖。
- AC-295-05：使用者層列 A、managed 列 B → 兩者都載入。managed 加上 `allowManagedMcpServersOnly: true` → 只有 B 載入。該鍵改放使用者層 → 兩者都載入。managed 只設該鍵、沒有白名單 → 兩者都載入，debug log 註明目前不限制伺服器。
- AC-295-06：以 `--mcp-config` 加 `--strict-mcp-config` 指定不在白名單的伺服器 → 封鎖。
- AC-295-07：`{"serverUrl": "https://${H}/*"}`，啟動環境沒有 `H`，專案設定的 `env` 有 `H` → 項目被忽略，伺服器封鎖。
- AC-295-08：`ommd mcp add` 加入不在白名單的伺服器 → 結束碼 1，設定檔不變。
- AC-295-09：`{"serverName": "a b"}` 或字串元素 → 載入報錯，含檔案路徑與 `allowedMcpServers[0]`。
- AC-295-11（FR-295-06，變數值）：`V` 設在啟動環境；每列另以字面值寫同一個規則，確認「無效」不是比對不到造成。

  | 規則 | 放行的 `V` → 伺服器 | 封鎖的 `V` → 伺服器 |
  |---|---|---|
  | `http://${V}/*` | `localhost:8080` → `http://localhost:8080/z`；`[::1]:8080` → `http://[::1]:8080/z`；`127.0.0.1` → `http://127.0.0.1/z` | `127.0.0.1:8080` → `http://127.0.0.1:8080/z` |
  | `https://${V}/*` | `a.test`、`A.TEST` → `https://a.test/mcp` | `*`、`*.test`、空字串、`u@a.test`、`a.test#`、`a.test` 加換行 → `https://a.test/mcp`；`a.test/x` → `https://a.test/x/mcp` |
  | `http://127.0.0.1:${V}/*` | `8080` → `http://127.0.0.1:8080/z` | `*`、`8080/z` → `http://127.0.0.1:8080/z/y` |
  | `https://a.test/x/${V}` | `y/z` → `https://a.test/x/y/z`；`y:1@b` → `https://a.test/x/y:1@b` | `../mcp`、`..\mcp`、`.%2e/mcp` → `https://a.test/mcp`；`*`、`y#k` → `https://a.test/x/y`；`y?k=1` → `https://a.test/x/y?k=1` |
  | `https://a.test${V}` | 空字串 → `https://a.test/mcp` | `/mcp` → `https://a.test/mcp`；`:8443` → `https://a.test:8443/mcp` |
  | `${V}://a.test/*` | `https` → `https://a.test/mcp` | `*` → `https://a.test/mcp` |
  | `${V}`、`${V}/*` | — | `https://a.test/mcp`、`https://a.test` → `https://a.test/mcp` |
  | `https://${V:-*.test}/*` | 未設 → `https://a.test/mcp` | `*.test` → `https://a.test/mcp` |
- AC-295-12（FR-295-06，不退回名稱）：遠端 `h`、stdio `c`。清單為 `{"serverUrl": "https://${V}/*"}`、`{"serverName": "h"}`、`{"serverName": "c"}`，`V` 分別為 `*`、空字串、未設 → `h` 封鎖，`c` 載入。加上 `{"serverUrl": "https://a.test/*"}`，`h` 為 `https://a.test/mcp` → `h` 載入。清單為 `{"serverCommand": ["sh", "${N}"]}`（`N` 未設）與兩個 `serverName` → `c` 封鎖，`h` 載入。
- AC-295-13（FR-295-05）：規則 `https://a.test/mcp` → `https://a.test/mcp`、`https://u:p@a.test/mcp`、`https://a.test:443/mcp` 載入；`https://a.test/mcp/`、`https://a.test/mcp?x=1` 封鎖。規則 `https://a.test/*`、`https://a.test` → 五者都載入。
- AC-295-10：使用者層列 A；未信任資料夾的專案設定列 B → B 封鎖。信任後 → B 可通過白名單檢查，仍須經專案伺服器核准。

# 相依

- REQ-115（格式與比對規則；D-094 已在 main）、REQ-066（`mcp` 子命令）、REQ-052（strict）、REQ-287（工具註冊）、REQ-293（資料夾信任）。
- 尚未完成的前置條件只有 D-114（FR-295-11 需要）。
- `managedMcpServers`、`managed-mcp.json` 與 claude.ai connector 不在本 REQ 範圍。

# 建議里程碑

開放線，Medium。放在 D-114 之後。

# 開放問題

無。FR-295-05 白名單不忽略結尾 `/` 與查詢字串，PM 2026-12-24 核可（照 CC）。

# 變更紀錄

- 2026-12-24：PM 採用 c55eb34ff，並核可 FR-295-05 白名單較嚴的兩點。
- 2026-12-24：FR-295-06 補「改變 URL 範圍」的定義、預設值與不退回名稱；FR-295-05 補白名單較嚴的兩點；新增 AC-295-11～13 與 CC 2.1.357 實測（SA-316，lead 要求）。
- 2026-12-22：初版（SA）。
- 2026-12-22：PM 採用。FR-295-03 補 debug log；前置條件更新為只剩 D-114。
