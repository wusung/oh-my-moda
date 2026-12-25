# REQ-341：沙箱代理埠、外部工具路徑與巢狀沙箱鍵

**狀態：** 已採用（PM 2026-12-25，backlog SA-404）；FR-341-04 專案層規則依 OQ-2 SA 修訂（2026-12-25，依 CC sandbox-admin-config）。**任務：** SA-404。
**相關：** REQ-073（沙箱本體、proxy、bwrap／socat 相依）、REQ-074（無關，僅列為區隔）、REQ-011（設定層級與驗證）、REQ-051（安全模式）。

# 功能描述
官方 settings-reference 定義四個沙箱進階鍵：`sandbox.network.httpProxyPort`、`sandbox.network.socksProxyPort`（使用者自備 proxy 埠）、`sandbox.socatPath`（managed，指定 socat 絕對路徑）、`sandbox.enableWeakerNestedSandbox`（容器內巢狀沙箱，降低隔離）。ommd 的 REQ-073 規定 proxy 與 bwrap／socat 相依，但未涵蓋這四個鍵；原始碼與 REQ 皆無命中。

# 歸屬
- REQ-073 FR-073-03 規定「一律經 proxy」，並未說明使用者自備 proxy 時 ommd 的 proxy 是否停用。本 REQ 補齊這項。
- `socatPath` 與 REQ-073 的「缺少相依程式」（Dependencies 分頁）相關，但 REQ-073 只說明缺少時的顯示，未說明自訂路徑。

# 實測
〔未實測〕本輪只做文件比對（官方 settings-reference，2026-12-25 擷取；保存於 `ommd-sandbox/sa-tmp/sa-patrol-20261225/settings-reference.md`，大小 503074 bytes，與先前擷取相同）。

# 功能需求
- **FR-341-01（httpProxyPort）：** 數字，本機 TCP 埠。設定後，沙箱內命令的 HTTP 流量改送該埠，ommd 不再執行自己的 proxy，且**停止套用** ommd 的網域清單與網路提示（使用者 proxy 接管過濾）。未設定時 ommd 執行自己的 proxy（REQ-073）。
  - 範圍限制（照 CC，sandbox-admin-config 同一條件）：managed 設 `sandbox.enabled: true` 且（`allowManagedDomainsOnly: true` 或 `allowUnsandboxedCommands: false`）時，專案與本機設定中的 `httpProxyPort` 被忽略（視為未設定，ommd 記錄一次警告）；其餘情況照常生效。
- **FR-341-02（socksProxyPort）：** 數字，本機 TCP 埠，語意同 FR-341-01（含同一條件下專案與本機層被忽略），套用於 SOCKS5 流量。兩埠可各自設定。
- **FR-341-03（socatPath）：** 字串，managed 來源。絕對路徑；相對路徑被丟棄，改用 `PATH` 尋找 `socat`。未設定時照 `PATH`。
  - 此路徑同時用於 REQ-073 的啟動相依檢查與每個沙箱命令的包裝。
- **FR-341-04（enableWeakerNestedSandbox）：** 布林，預設 `false`。`true` 時，沙箱在無特權 Docker 容器內執行，bwrap 無法掛載新的 `/proc`，改為 bind 掛載容器既有的 `/proc`（會暴露行程資訊，隔離降低）。
  - 專案（`.claude/settings.json`）與本機（`.claude/settings.local.json`）設定的 `true`：只有在 managed 設定同時滿足下列兩條件時才被忽略，其餘情況照常生效（CC sandbox-admin-config「Limit how a repository can loosen Bash sandboxing」）：(1) managed 設定 `sandbox.enabled: true`；(2) managed 設定 `sandbox.network.allowManagedDomainsOnly: true` 或 `sandbox.allowUnsandboxedCommands: false`。
    - 忽略時：專案與本機的 `true` 視為未設定，ommd 記錄一次警告（CC 文件：開發者可能看不到提示，ommd 仍應寫入 stderr 或 `ommd sandbox` 輸出）。
    - 不忽略時：照 FR-341-04 本文生效，並說明隔離降低。
  - 啟用時，ommd 必須在 stderr 或 `ommd sandbox` 輸出中說明隔離降低，不得靜默生效。
- **FR-341-05（驗證）：** 埠為非數字或超出 1–65535 時，依 REQ-011 的驗證規則處理，不得讓整個 settings 檔失效。`socatPath` 型別錯誤同。

# 非功能需求
- NFR-341-01：本 REQ 新增的讀取不得改變 REQ-073 NFR-073-01 的額外時間上限（20 ms 中位數）。

# 驗收條件
- AC-341-01（FR-341-01）：`httpProxyPort: 18080`（managed 未限制）且沙箱啟用，命令 `curl` 經 `HTTP_PROXY`／連線流量到達該埠；ommd 自己的 proxy 不監聽。
- AC-341-02（FR-341-01）：(a) managed 設 `sandbox.enabled: true`、`allowManagedDomainsOnly: true`，專案層寫入 `httpProxyPort` → 忽略，沙箱仍使用 ommd proxy，有一次警告；(b) managed 設 `sandbox.enabled: true`、`allowUnsandboxedCommands: false`（不設 allowManagedDomainsOnly），專案層寫入 `httpProxyPort` → 同樣忽略；(c) managed 只設 `sandbox.enabled: true`，專案層寫入 → 照常生效。`socksProxyPort` 同樣測（FR-341-02）。
- AC-341-03（FR-341-02）：`socksProxyPort` 設定後，SOCKS5 流量改送該埠。
- AC-341-04（FR-341-03）：managed `socatPath` 指向自建的假 socat（絕對路徑）→ 相依檢查與包裝使用該檔；相對路徑 → 丟棄，使用 `PATH`。
- AC-341-05（FR-341-04）：`enableWeakerNestedSandbox: true` → 啟用時有隔離降低的說明；(a) managed 未設上述兩條件：專案層 `true` 生效並有隔離降低說明；(b) managed 設 `sandbox.enabled: true` 與 `allowManagedDomainsOnly: true`：專案層 `true` 被忽略並有一次警告。
- AC-341-06（FR-341-05）：`httpProxyPort: "abc"` → 不報錯，該鍵忽略，其他設定生效。

# 相依與部署
- 依 REQ-073 的沙箱實作與 REQ-011 的驗證。
- FR-341-04 依賴容器環境實測，無法在本機 Ubuntu 直接驗證（見 OQ-3）。

# 不在範圍
- `sandbox.ripgrep`、`sandbox.bwrapPath`、`sandbox.allowNestedUserNamespaces`：已在 REQ 總表或 REQ-073 中出現，本 REQ 不重複判定。
- macOS 專用沙箱鍵（`allowMachLookup`、`allowAppleEvents` 等）。

# 開放問題
- **OQ-1（proxy 停用語意，已裁決 PM 2026-12-25）：** 照 CC。設定使用者自備 proxy 埠時，ommd 停止套用 REQ-073 網域清單與網路提示；FR-341-01、02 依此。
- **OQ-2（專案層 enableWeakerNestedSandbox，PM 2026-12-25 裁決保守處理，SA 補擷取後修訂）：** SA 擷取 CC sandbox-admin-config（2026-12-25，`ommd-sandbox/sa-tmp/sa-patrol-20261225/sandbox-admin-config.md`）後，CC 規則為：只有 managed 設 `sandbox.enabled: true` 且（`allowManagedDomainsOnly: true` 或 `allowUnsandboxedCommands: false`）時，專案與本機的 `enableWeakerNestedSandbox: true` 才被忽略。無此 managed 條件時 CC 不忽略。SA 修訂為照 CC 規則（見 FR-341-04），與 PM 保守預設不同，請 PM 確認是否採用。**PM 2026-12-25 裁決：採用 SA 修訂（照 CC）。** 理由：產品原則對標 Claude Code；忽略條件是 managed 政策顯式啟用，不是 ommd 自行放寬；未忽略時 FR-341-04 要求的隔離降低說明必須輸出，不得靜默生效。**範圍補正（請 SA 修訂）：** CC 同一條件也忽略專案與本機的 `httpProxyPort`、`socksProxyPort`，而 FR-341-01、AC-341-02 目前只在 `allowManagedDomainsOnly` 時限制。FR-341-01、02 的忽略條件須改為同一組條件（managed `sandbox.enabled: true` 且 `allowManagedDomainsOnly: true` 或 `allowUnsandboxedCommands: false`）。
- **OQ-3（驗收環境，已裁決 PM 2026-12-25）：** FR-341-04 列為外部環境驗收項目（無特權 Docker 容器），不阻擋 SA-404 其他條目；由 PM 另行安排環境，不自行付費。

# 變更紀錄
- 2026-12-25：新增草案（SA，cc-changelog 巡檢 UPTODATE v2.1.358 後的總表缺口）。
- 2026-12-25：PM 採用（SA-404）；OQ-1～3 裁決寫入開放問題段。
- 2026-12-25：SA 依 OQ-2 補擷取 CC sandbox-admin-config，FR-341-04、AC-341-05 改為 CC 的 managed 條件規則（與 PM 保守預設不同，待 PM 確認）。
- 2026-12-25：同一條件補上 `httpProxyPort`、`socksProxyPort`（FR-341-01、02、AC-341-02）。
