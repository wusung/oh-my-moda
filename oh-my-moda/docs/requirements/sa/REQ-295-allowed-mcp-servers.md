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

- 白名單的 `serverName` 只能含英數字、`-`、`_`。名稱由使用者自訂，不能當作安全控制。
- 變數展開使用啟動時的環境與 managed 的 `env`。展開後會改變 URL 的 scheme、host 或 path 範圍時，忽略該項目（黑名單則仍生效）。
- `--mcp-config` 與 `--strict-mcp-config` 都不能繞過白名單。
- 使用者在 `/mcp` 重新連線或重新啟用伺服器時，再檢查一次。

# 使用者故事

作為組織管理員，我想列出核准的 MCP 伺服器，讓使用者無法載入清單以外的伺服器。

# 功能需求 (FR)

- FR-295-01：支援 `allowedMcpServers`。項目格式依 REQ-115 FR-115-08，另限制 `serverName` 只能含英數字、`-`、`_`。
- FR-295-02：未設定時不限制；任一有效來源設定了白名單（包含空陣列）就啟用檢查，各來源的項目取聯集。
- FR-295-03：managed 設定 `allowManagedMcpServersOnly: true` 時，忽略其他層的 `allowedMcpServers`。該鍵寫在非 managed 層時不生效，並在 debug log 記錄。managed 只設此鍵而沒有白名單時，視為未設定白名單，並在 debug log 註明目前不限制伺服器（官方未載明，ommd 自訂）。
- FR-295-04：先檢查黑名單，再檢查白名單，兩者都通過才載入。
- FR-295-05：依伺服器類型比對，規則如上表。`serverUrl`、`serverCommand` 的比對依 REQ-115 FR-115-09～11。
- FR-295-06：變數展開依 REQ-115 FR-115-12 的釘選環境，但不從其他設定檔補值。變數沒有值也沒有預設值，或展開後改變 URL 的 scheme、host、path 範圍時，忽略該項目。白名單因此沒有有效項目時，仍視為已設定，也就是全部封鎖。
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
- AC-295-10：使用者層列 A；未信任資料夾的專案設定列 B → B 封鎖。信任後 → B 可通過白名單檢查，仍須經專案伺服器核准。

# 相依

- REQ-115（格式與比對規則；D-094 已在 main）、REQ-066（`mcp` 子命令）、REQ-052（strict）、REQ-287（工具註冊）、REQ-293（資料夾信任）。
- 尚未完成的前置條件只有 D-114（FR-295-11 需要）。
- `managedMcpServers`、`managed-mcp.json` 與 claude.ai connector 不在本 REQ 範圍。

# 建議里程碑

開放線，Medium。放在 D-114 之後。

# 開放問題

無。

# 變更紀錄

- 2026-12-22：初版（SA）。
- 2026-12-22：PM 採用。FR-295-03 補 debug log；前置條件更新為只剩 D-114。
