# REQ-343：沙箱違規報告抑制、受管讀取路徑與檢視模式鍵

**狀態：** 已採用（PM 2026-12-26，backlog SA-406，Blocked，不派工；SA 2026-12-26 cc-changelog 巡檢 UPTODATE v2.1.358 後的總表缺口）。**任務：** 見 OQ 裁決；解除條件見 backlog SA-406。
**相關：** REQ-073（沙箱本體；第 87 行已明文延後 `ignoreViolations` 等鍵）、REQ-011（設定層級與驗證）、REQ-341（沙箱代理埠，同批）、REQ-338（顯示偏好，同批）。

# 功能描述
三個 CC 設定鍵尚未在 REQ 中定義，且原始碼與 REQ 皆無對應條文：
- `sandbox.ignoreViolations`：對已知會被沙箱拒絕的探測（例如啟動時讀 `/etc/hosts` 的工具）隱藏違規報告。沙箱仍擋下存取，只抑制報告，也不進入模型看見的內容。
- `sandbox.filesystem.allowManagedReadPathsOnly`（managed）：只採用 managed 來源的 `allowRead` 項目；`denyRead` 仍合併所有來源。
- `viewMode`：啟動時的對話檢視模式，`"default"`、`"verbose"` 或 `"focus"`，覆寫 `/focus` 的黏著選擇與 `verbose` 設定。

# 歸屬
- REQ-073 第 87 行寫明「CC 另可用 managed 的 `network.allowManagedDomainsOnly` 鎖定，並涵蓋 ommd 尚未支援的鍵（`allowRead`、`ignoreViolations` 等）；日後實作這些鍵時一併遵守」。本 REQ 是該延後事項的規格化。
- `viewMode` 與 `/focus`、`verbose` 相關；ommd 是否已有 focus／verbose 檢視，SA 未查證（見 OQ-2）。

# 實測
〔未實測〕本輪只做文件比對（官方 settings-reference，2026-12-26 重新擷取，`ommd-sandbox/sa-tmp/sa-patrol-20261225/settings-reference.md`，大小 503074 bytes）。

# 功能需求
- **FR-343-01（ignoreViolations）：** 物件，鍵為命令子字串，值為違規子字串陣列（通常是路徑）。命中時該違規不寫入違規報告，也不進入模型看得見的違規訊息。
  - 沙箱本身仍拒絕存取（只抑制報告）。
  - 專案與本機設定受 CC 限制（sandbox-admin-config「Repository settings under an admin-required sandbox」）：managed 設 `sandbox.enabled: true` 且（`allowManagedDomainsOnly: true` 或 `allowUnsandboxedCommands: false`）時，專案與本機的 `ignoreViolations` 項目被忽略（與 REQ-341 OQ-2 同一條件）。
  - 依賴 REQ-073 的違規報告機制；ommd 若無違規報告，本鍵只需接受、不報錯。
- **FR-343-02（allowManagedReadPathsOnly）：** managed 來源的布林，預設 `false`。`true` 時，`filesystem.allowRead` 只採用 managed 來源的項目；`denyRead` 仍合併所有已載入的來源。
  - 與 REQ-073 的 `allowRead` 合併規則一致，只改變來源過濾。
  - 只在 managed 來源有效；其他來源的同名鍵不生效，也不報錯。
- **FR-343-03（viewMode）：** 字串，`"default"`、`"verbose"`、`"focus"` 其中之一，預設未設定（沿用 `verbose` 設定與最後一次 `/focus`）。設定後覆寫兩者，於啟動時套用。
  - 無效值依 REQ-011 處理，不影響其他設定。
  - 適用範圍依 OQ-2 裁決。

# 非功能需求
- NFR-343-01：`ignoreViolations` 比對的額外成本不得超過沙箱單次違規處理時間的 1%（違規極少發生，量測於違規路徑）。

# 驗收條件
- AC-343-01（FR-343-01）：`ignoreViolations: {"ls": ["/etc/hosts"]}`，沙箱內 `ls /etc/hosts` 仍被拒絕（存取不變），違規報告不含該項目。`ls /etc/passwd` 的違規照常報告。
- AC-343-02（FR-343-01）：managed `sandbox.enabled: true` 與 `allowManagedDomainsOnly: true`，專案層寫入 `ignoreViolations` → 忽略，違規報告照常出現，並有一次警告。
- AC-343-03（FR-343-02）：managed `allowManagedDomainsOnly` 未設，使用者層與 managed 各設 `allowRead` 項目，`allowManagedReadPathsOnly: true` → 只有 managed 項目生效；`denyRead` 兩層皆生效。
- AC-343-04（FR-343-03）：`viewMode: "focus"`、`verbose: true` 同時設定 → 啟動為 focus 檢視；移除 `viewMode` → 回到 verbose 設定。
- AC-343-05（FR-343-03）：`viewMode: "nope"` → 忽略，啟動正常，不影響其他設定。

# 不在範圍
- 其他沙箱 macOS 專用鍵（`allowMachLookup`、`allowAppleEvents`、`allowLocalBinding`、`enableWeakerNetworkIsolation`）：REQ-073 已涵蓋 `allowLocalBinding` 的平台差異，其餘 macOS 專用鍵不在 ommd 主要平台（Linux）驗收範圍。
- `permissionExplainerEnabled`：文件標明僅 v2.1.256 及更早版本有效，ommd 不適用。
- `skipWebFetchPreflight`：CC 在 WebFetch 前將主機名傳送至 `api.anthropic.com`；ommd 使用 moda 端點，此鍵不適用（AGENTS 產品原則：moda 平台例外），需 PM 確認是否列為不適用。
- Claude.ai、Desktop、Chrome、SSH、政策助手（policyHelper）、Remote Control 與企業登入相關鍵：CC 雲端或桌面端功能，ommd 無對應產品面，列不適用，不逐鍵判定。

# 開放問題
- **OQ-1（ignoreViolations 相依）：** ommd 是否已有沙箱違規報告機制（REQ-073）？若無，FR-343-01 的驗收改為「鍵被接受、不報錯」，報告抑制延後。由 PM 或 Lead 判定。
  - **PM 裁決（2026-12-26）：** 無違規報告機制（`crates/` 內無沙箱違規報告程式）。FR-343-01 報告抑制延後，待 REQ-073 違規報告機制另案實作。本批只要求鍵被接受、不報錯；未知鍵已被容忍（`settings/tests.rs` 的 `someUnknownFutureKey` 覆蓋）。AC-343-01、AC-343-02 延後。
- **OQ-2（viewMode 範圍）：** ommd 是否有 `/focus`、`verbose` 檢視？SA 未查證。若無，`viewMode` 列不適用，只接受不報錯。由 PM 裁決。
  - **PM 裁決（2026-12-26）：** ommd 無 `/focus`，無 `verbose` 設定（`verbose` 僅為 CLI 旗標）。`viewMode` 不實作、不列驗收，只接受不報錯。AC-343-04 延後。若日後實作 focus 檢視，依對標 CC 另立需求，並與 REQ-338 顯示偏好一併評估。
- **OQ-3（skipWebFetchPreflight 不適用）：** 列不適用的理由是 moda 端點取代 `api.anthropic.com`，需 PM 確認。
  - **PM 裁決（2026-12-26）：** 核准不適用。ommd 的 WebFetch 走 moda 端點，不向 `api.anthropic.com` 送主機名（AGENTS 產品原則 moda 平台例外）。
- **FR-343-02 延後（PM 裁決 2026-12-26）：** 依 SA-340 第一版不含 `allowManagedReadPathsOnly`（PM 2026-12-23），本條與 AC-343-03 延後，待 SA-340 合入 main 後另派。

# 變更紀錄
- 2026-12-26：新增草案（SA，cc-changelog 巡檢 UPTODATE v2.1.358 後的總表缺口）。
- 2026-12-26：PM 採用（backlog SA-406，Blocked）；OQ-1 延後違規報告，OQ-2 viewMode 不實作（接受不報錯），OQ-3 核准不適用；FR-343-02 延後至 SA-340 後。
