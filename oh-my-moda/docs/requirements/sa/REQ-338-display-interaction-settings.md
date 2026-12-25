# REQ-338：顯示、複製與通知偏好設定鍵

**狀態：** 草案（SA 2026-12-25，cc-changelog 巡檢 UPTODATE v2.1.358 後的總表缺口檢查）。**任務：** 待 PM 分派。
**相關：** REQ-074（checkpointing，`fileCheckpointingEnabled` 見 REQ-339）、REQ-337（同批巡檢）、REQ-318（多行輸入）、REQ-335（輸入列游標）、REQ-003（`/config`）、REQ-011（設定層級與驗證）。

# 功能描述
Claude Code 有一批只控制顯示、複製、通知與輸入列外觀的設定鍵。這些鍵不改變工具權限、模型或會話內容，但使用者會在 `settings.json` 寫入，且 `/config` 會寫入其中部分。ommd 目前對這些鍵沒有任何讀取（`rg` 於 ommd 原始碼與 `docs/requirements/` 皆無命中），且總表沒有對應列。

# 歸屬
- 本 REQ 只涵蓋**鍵的讀取、驗證與行為對照**，不新增 ommd 尚無的 UI 功能。
- 每個鍵的決定：ommd 已有對應功能 → 讀取並遵循；沒有對應功能 → 設定載入不報錯、值不生效、列在不適用清單。是否新增功能由 PM 裁決（見 OQ-1）。
- 不含 fullscreen 渲染本體（REQ 另案）、Remote Control 通知（ommd 無 Remote Control，見不在範圍）。

# 實測
〔未實測〕本輪只做文件與原始碼比對。CC 行為以官方 settings-reference 為準（2026-12-25 擷取，`ommd-sandbox/sa-tmp/sa-396/doc/settings-reference.md`，對應 `### \`<鍵>\`` 段落）。

# 功能需求
- **FR-338-01（設定讀取與驗證）：** 下列鍵皆為 Boolean、string 或 array（型別見附表），型別正確時必須被接受；型別錯誤時依 REQ-011 的驗證規則處理，不得讓整個 settings 檔靜默失效。
- **FR-338-02（顯示）：** 下列鍵控制顯示：
  - `autoScrollEnabled`（布林，預設 true）：fullscreen 中新輸出是否自動捲到底部。
  - `wheelScrollAccelerationEnabled`（布林，預設 true）：快速捲動時滑鼠滾輪是否加速。
  - `syntaxHighlightingDisabled`（布林，預設 false）：true 時 diff、程式碼區塊與檔案預覽以純文字顯示。
  - `maxProseWidth`（整數，最小 40，CC v2.1.282+）：限制 Claude 回應文字的寬度；表格與程式碼區塊仍用完整寬度。
  - `emojiCompletionEnabled`（布林，預設 true）：`:` 加代碼時顯示 emoji 建議，並將完整代碼替換為 emoji。
  - `terminalProgressBarEnabled`（布林）：Claude 工作時向終端機回報進行中狀態（分頁或工作列進度）。
  - `terminalTitleFromRename`（布林）：false 時 `/rename` 與 `--name` 不改變終端機分頁標題。
  - `footerLinksRegexes`（陣列，正則）：輸出符合正則時，在輸入框下方的 footer 顯示可點擊徽章。
  - `prStatusFooterEnabled`（布林）：footer 顯示目前分支的 PR／MR 狀態徽章。
  - `awaySummaryEnabled`（布林，預設 true）：離開終端機數分鐘後返回時，顯示一行會話摘要。
- **FR-338-03（複製與編輯）：** 下列鍵控制複製與外部編輯：
  - `copyOnSelect`（布林，預設 true）：滑鼠選取完成時自動複製（fullscreen 與 agent view）。
  - `copyFullResponse`（布林，預設 false）：`/copy` 不顯示選擇器，直接複製完整回應。
  - `diffTool`（字串，預設 `"auto"`）：編輯確認的 diff 在已連接的 IDE 中顯示（VS Code、JetBrains）。
  - `externalEditorContext`（布林，預設 false）：`Ctrl+G` 開啟外部編輯器時，buffer 開頭帶上 Claude 上一則回應（`#` 註解行）。
  - `spellcheck`（物件：`enabled`、`checker`、`language`、`color`）：在輸入框中底線標示拼字錯誤，使用者自行安裝拼字檢查器；只檢查輸入框文字。
- **FR-338-04（通知）：** `showNotificationPreviews`（布林）控制桌面通知是否預覽對話內容。`inputNeededNotifEnabled` 只在 Remote Control 連線時傳送，ommd 不適用（見不在範圍）。
- **FR-338-05（不支援時的行為）：** 若 ommd 無對應功能，該鍵必須被接受、不報錯、不影響其他設定，並在不適用清單中記錄理由（見 OQ-1）。
- **FR-338-06（`/config`）：** 若 ommd 的 `/config` 已存在，且對應功能已實作，對應鍵必須在 `/config` 可見並寫入使用者設定；未實作的鍵不得出現在 `/config`（避免顯示不生效的選項）。

# 非功能需求
- NFR-338-01：設定讀取的新增耗時不得超過現有設定載入的 10%（與 REQ-011 量測方法相同）。

# 驗收條件
- AC-338-01（FR-338-01）：settings 含全部鍵、型別正確 → 載入成功，無「did not load」訊息。
- AC-338-02（FR-338-01）：`autoScrollEnabled: "nope"`（型別錯誤）→ 依 REQ-011 處理，整個 settings 檔仍生效（以 hooks 或權限規則作為對照）。
- AC-338-03（FR-338-02）：`syntaxHighlightingDisabled: true` 時，diff 輸出不含語法高亮的 ANSI 色碼（若 ommd 已有高亮）。
- AC-338-04（FR-338-03）：`copyFullResponse: true` 時 `/copy` 直接複製，不顯示選擇器（若 `/copy` 已實作）。
- AC-338-05（FR-338-05）：未實作的鍵全部設為非預設值，`ommd -p` 執行成功，stdout 與未設定時相同。
- AC-338-06（FR-338-06）：`/config` 列表不含未實作的鍵。

# 附表：鍵、型別、預設值（來源：官方 settings-reference）

| 鍵 | 型別 | 預設 | ommd 狀態（2026-12-25 原始碼與 REQ 比對） |
|---|---|---|---|
| autoScrollEnabled | Boolean | true | 未實作 |
| wheelScrollAccelerationEnabled | Boolean | true | 未實作 |
| syntaxHighlightingDisabled | Boolean | false | 未實作 |
| maxProseWidth | 整數（最小 40） | 未設定 | 未實作 |
| emojiCompletionEnabled | Boolean | true | 未實作 |
| terminalProgressBarEnabled | Boolean | true | 未實作 |
| terminalTitleFromRename | Boolean | true | 未實作 |
| footerLinksRegexes | array of regex | 未設定 | 未實作 |
| prStatusFooterEnabled | Boolean | true | 未實作 |
| awaySummaryEnabled | Boolean | true | 未實作 |
| copyOnSelect | Boolean | true | 未實作 |
| copyFullResponse | Boolean | false | 未實作 |
| diffTool | string（`auto` 等） | "auto" | 未實作 |
| externalEditorContext | Boolean | false | 未實作 |
| spellcheck | object（`enabled`、`checker`、`language`、`color`） | 未設定（關閉） | 未實作 |
| showNotificationPreviews | Boolean | true（逐步推出） | 未實作 |
| inputNeededNotifEnabled | Boolean | 未設定 | 未實作（Remote Control 限定） |

# 相依與部署
- 依 REQ-011 的設定驗證；不依賴其他實作。
- 各鍵的實作可分批；FR-338-05 的「不支援」列為獨立可交付的最小範圍。

# 不在範圍
- fullscreen 渲染本體與滑鼠捲動（另案，需 PM 立 REQ）。
- Remote Control 相關通知（ommd 無 Remote Control）。
- `keybindingFlavor`（文件標示 v2.1.261 起已棄用、無效）：只需接受、不報錯，不另立功能。
- `showThinkingSummaries`、`autoMode.classifyAllShell`、沙箱進階鍵，未在本 REQ 判定（見 OQ-2）。

# 開放問題
- **OQ-1（範圍）：** 上表哪些鍵要實作、哪些列不適用？SA 建議：`copyOnSelect`、`copyFullResponse`、`autoScrollEnabled`、`syntaxHighlightingDisabled`、`awaySummaryEnabled` 優先（ommd 已有對應互動路徑時才實作）；其餘列不適用。由 PM 裁決。
- **OQ-2（未判定鍵）：** `showThinkingSummaries`、`autoMode.classifyAllShell`、`sandbox.*` 進階鍵未在本 REQ 判定，需另案或併入 REQ-073／REQ-289。由 PM 指定。

# 變更紀錄
- 2026-12-25：新增草案（SA，cc-changelog 巡檢 UPTODATE v2.1.358 後的總表缺口）。
