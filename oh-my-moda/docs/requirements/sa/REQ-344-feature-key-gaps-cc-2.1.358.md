# REQ-344：既有功能的設定鍵缺口（autoConnectIde、autoInstallIdeExtension、disableAgentView、leftArrowOpensAgents、voiceEnabled、isolatePeerMachines）

**狀態：** 未實作（待 PM 分派；backlog 編號未指定）。
**來源：** Claude Code 官方 settings-reference（2026-12-26 擷取，`ommd-sandbox/sa-tmp/sa-patrol-20261225/settings-reference.md`）；changelog 比對已到 v2.1.358（`cc-changelog.sh` UPTODATE）。
**相關：** REQ-041（IDE 連線）、REQ-084（agent view）、REQ-089（語音聽寫）、REQ-140／REQ-148（跨會話訊息）、REQ-011（設定層級與驗證）。

# 功能描述
官方 settings-reference 的六個鍵，各自對應一個既有 REQ 的功能。ommd 原始碼與 REQ 內文都沒有以這六個鍵名讀取設定（完整鍵名比對）。功能本體多數未實作（REQ-041、REQ-084、REQ-089 皆為「未實作」），因此本 REQ 只規範「鍵的讀取、驗證與歸屬」；鍵的實際效果隨其歸屬 REQ 實作時一併生效。

# 歸屬與本 REQ 的範圍

| 鍵 | 官方定義（摘要） | 歸屬 REQ | 本 REQ 範圍 |
|---|---|---|---|
| `autoConnectIde` | 從外部終端啟動時，自動連接執行中的 VS Code／JetBrains IDE（global config） | REQ-041 | 讀取、驗證；效果隨 REQ-041 |
| `autoInstallIdeExtension` | 允許 `/ide` 從外部終端安裝 IDE 擴充功能（global config） | REQ-041 | 讀取、驗證；效果隨 REQ-041 |
| `disableAgentView` | 關閉背景 agent 與 agent view | REQ-084 | 讀取、驗證；效果隨 REQ-084 |
| `leftArrowOpensAgents` | 關閉會話中 `←` 將會話背景化並開啟 agent view（global config） | REQ-084 | 讀取、驗證；效果隨 REQ-084 |
| `voiceEnabled` | 以舊版單鍵形式開啟語音聽寫 | REQ-089 | 讀取、驗證；是否實作由 PM 裁決（OQ-2） |
| `isolatePeerMachines` | 寄送 SendMessage 至其他機器的會話前，要求使用者核准 | REQ-148（跨機器部分） | 讀取、驗證；效果隨 REQ-148 AC-148-03 的跨機器能力 |

# 功能需求

- **FR-344-01（鍵讀取與驗證）：** 六個鍵全部納入 REQ-011 的設定讀取與驗證。
  - 布林型別錯誤時，依 REQ-011 處理（整份設定檔不載入或該鍵忽略，以 REQ-011 為準）。
  - 未設定時，各鍵依官方預設（未列預設的鍵視為未設定）。
  - 讀取到合法值後，不得報錯，也不得影響其他設定。
- **FR-344-02（生效範圍）：** 六個鍵的效果在歸屬 REQ 實作時才生效。在歸屬 REQ 未實作前，鍵只讀取、不生效，不產生警告。
- **FR-344-03（isolatePeerMachines 的前提）：** 只有在 REQ-148 的跨機器能力實作後才有實際效果。在此之前，本鍵只讀取。
  - 官方規則：任一層設為 `true` 即生效；專案層可以開啟、不能關閉。REQ-148 實作時須依此規則合併。
- **FR-344-04（voiceEnabled 的前提）：** REQ-089 所述語音聽寫限 Claude.ai 帳號登入。ommd 不以 Claude.ai 帳號登入，是否實作由 PM 裁決（OQ-2）；本 REQ 不規範其行為。

# 非功能需求
- NFR-344-01：六個鍵的讀取不得增加超過 5 ms 的啟動時間（本機讀取）。

# 驗收條件
- AC-344-01：設定檔含六個鍵的合法值時，ommd 啟動不報錯，其他設定照常生效。
- AC-344-02：`voiceEnabled` 與 `isolatePeerMachines` 型別錯誤（例：字串）時，依 REQ-011 的驗證結果處理，不影響其他鍵。
- AC-344-03：歸屬 REQ 尚未實作時，六個鍵不產生效果，也不輸出警告。

# 未決問題（OQ）
- **OQ-1：** 六個鍵的讀取是否需在 `/config` 顯示？（建議：不顯示，依 REQ-338、REQ-339 同樣的處理方式，留待 PM 裁決。）
- **OQ-2：** `voiceEnabled` 是否實作？ommd 不以 Claude.ai 登入，與 REQ-089「限 Claude.ai 帳號」衝突。PM 裁決：實作、不適用，或延後。

# 變更紀錄
- 2026-12-26：新增（官方 settings-reference 缺口，依 cc-changelog UPTODATE v2.1.358 巡檢）。
