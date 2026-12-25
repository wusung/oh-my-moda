# REQ-342：功能開關與外掛清單鍵（enableWorkflows、disableBundledSkills、showThinkingSummaries、prependPlugins、appendPlugins）

**狀態：** 已採用（PM 2026-12-25，backlog SA-405）。**任務：** SA-405。
**相關：** REQ-035／REQ-016（工具與 agent，workflows 相關）、REQ-063／REQ-164（外掛與 managed 市集）、REQ-165（managed 外掛限定）、REQ-011（設定層級與驗證）、REQ-003（`/config`）、（思考內容顯示目前無 REQ，見 OQ-2）。

# 功能描述
官方 settings-reference 定義五個功能開關與清單鍵：`enableWorkflows`（workflows 功能開關）、`disableBundledSkills`（停止載入內建 skills）、`showThinkingSummaries`（互動會話中顯示 extended thinking 摘要）、`prependPlugins` 與 `appendPlugins`（外掛清單，前置或後置於既有外掛）。ommd 對這五個鍵均無讀取（原始碼無命中；REQ 無命中）。

# 歸屬
- `prependPlugins`、`appendPlugins`：REQ-063、REQ-164 處理外掛與 managed 市集，未規定這兩個清單鍵。
- `showThinkingSummaries`：REQ 中只有一處提及（見 OQ-2），未定義鍵。
- `enableWorkflows`、`disableBundledSkills`：REQ 無條文。

# 實測
〔未實測〕本輪只做文件比對（官方 settings-reference，2026-12-25 擷取，`ommd-sandbox/sa-tmp/sa-patrol-20261225/settings-reference.md`）。

# 功能需求
- **FR-342-01（enableWorkflows）：** 布林。未設定時，workflows 功能開啟，但 Pro 方案預設關閉（CC 行為）。ommd 無 CC 方案概念，故預設值由 PM 裁決（OQ-1）。
  - `true` 或 `false` 明確設定時，以設定為準。
  - 功能關閉時，workflow 相關指令與工具不出現在可用清單。
- **FR-342-02（disableBundledSkills）：** 布林，預設未設定（內建 skills 載入）。`true` 時，內建 skills 不載入，使用者與專案 skills 照常載入。
- **FR-342-03（showThinkingSummaries）：** 布林，預設 `false`。`true` 時，互動會話中以 `Ctrl+O` 展開 extended thinking 可看到完整摘要；`false` 或未設定時，Anthropic API 遮蔽 thinking 區塊，CC 顯示折疊的 stub（CC 文件所述）。
  - 依賴模型是否支援 extended thinking（REQ 中的 effort 與模型設定）。
- **FR-342-04（prependPlugins、appendPlugins）：** 字串陣列，每項為 `plugin-name@marketplace-name`。
  - 只在 managed 來源有效；使用者層只有在「機器沒有 managed settings 或 managed-mcp.json」且「會話的憑證不是 Team／Enterprise 的 `/login`」時才讀取（CC 文件所述）。ommd 無 Team／Enterprise 憑證概念，該條件的對應由 PM 裁決（OQ-3）。
  - `prependPlugins` 的外掛載入於既有外掛之前，`appendPlugins` 於之後。
  - 與 REQ-165（strictPluginOnlyCustomization）與 REQ-164（managed 市集政策）的限制一致：受 `strictKnownMarketplaces` 與 `blockedMarketplaces` 約束，不得繞過。
- **FR-342-05（驗證）：** 布林欄位型別錯誤、清單項目格式錯誤（缺 `@`）時，依 REQ-011 處理；格式錯誤的項目被忽略，其餘項目生效。

# 非功能需求
- NFR-342-01：清單讀取不得增加超過 5 ms 的啟動時間（本機讀取，無網路）。

# 驗收條件
- AC-342-01（FR-342-01）：`enableWorkflows: false` → workflow 工具與指令不在可用清單。
- AC-342-02（FR-342-02）：`disableBundledSkills: true` → 內建 skills 不列出；使用者 skill 仍列出。
- AC-342-03（FR-342-03）：`showThinkingSummaries: true`，`Ctrl+O` 展開 → 顯示完整摘要；未設定 → 顯示折疊 stub（以 mock API 回應驗證，不得使用真實金鑰）。
- AC-342-04（FR-342-04）：managed `prependPlugins: ["a@m"]`，既有外掛 `b@m` → 載入順序 a 在 b 之前；`appendPlugins` 反之。
- AC-342-05（FR-342-04）：外掛市集被 `blockedMarketplaces` 擋下 → 不載入，即使列於 `prependPlugins`。
- AC-342-06（FR-342-05）：`appendPlugins: ["noat"]`（缺 `@`）→ 該項忽略，啟動正常。

# 相依與部署
- 依 REQ-011、REQ-063、REQ-164、REQ-165。
- FR-342-03 依賴模型 extended thinking 能力（REQ 中的 effort 條文）。

# 不在範圍
- 內建 skills 本體清單（REQ-151 與 skill 相關 REQ 已涵蓋 skill 機制）。
- Team／Enterprise 方案的憑證判斷（ommd 無此概念）。

# 開放問題
- **OQ-1（enableWorkflows，已裁決 PM 2026-12-25）：** ommd 目前沒有 workflows 功能（原始碼無對應實作）。鍵接受、不報錯、不生效，列於不適用清單；FR-342-01 的「功能關閉」行為不實作。功能若日後新增，預設由當時的 REQ 另定。
- **OQ-2（showThinkingSummaries，已裁決 PM 2026-12-25）：** 併入本 REQ 的 FR-342-03，不另立 REQ。理由：ommd 已有 thinking 實作（`oh-my-moda-model/src/thinking.rs`），鍵屬顯示設定。實作前 sa 須確認 ommd 的 `Ctrl+O` 展開路徑與折疊 stub 是否存在；不存在則本鍵列不適用。
- **OQ-3（prependPlugins 使用者層條件，已裁決 PM 2026-12-25）：** 採 SA 建議。使用者層讀取不受 Team／Enterprise 條件限制（ommd 無此概念）；managed 層為主；兩層都受 `strictKnownMarketplaces` 與 `blockedMarketplaces` 約束（FR-342-04、AC-342-05）。

# 變更紀錄
- 2026-12-25：新增草案（SA，cc-changelog 巡檢 UPTODATE v2.1.358 後的總表缺口）。
- 2026-12-25：PM 採用（SA-405）；OQ-1～3 裁決寫入開放問題段。
