# 功能描述
當 managed settings 中宣告的 hooks 在啟動（或設定重載）時無法載入，系統必須在對話中（互動模式）以及非互動主機（如 `-p`／SDK 類執行環境）發出警告，明確指出哪些 hooks 未能載入與原因，而不是靜默略過。

# Claude Code 行為（含來源）
- Claude Code 2.1.329（2026-11-19）changelog（Added 節），原文：
  - "Added a warning in the conversation, in Claude Desktop and other non-interactive hosts, when hooks in managed settings fail to load"
- 相關既有行為：2.1.330 changelog 另改進 hook 失敗的呈現（transcript 中以紅色標示、hook 阻擋時以黃色標示並附原因），以及 managed settings 中 hook 相關的信任模型（REQ-004-hooks、REQ-030-hooks、REQ-113-preskill-shell-command-hook、REQ-117-trust-prompt-settings-provenance）。
- 來源：`https://code.claude.com/docs/en/changelog`（2026-12-05 取得）。

# 使用者故事
作為組織管理員，我透過 managed settings 統一部署 hooks（例如合規檢查）。當某些 hooks 因路徑錯誤、權限不足或格式錯誤而無法載入時，我希望使用者與執行主機（CI、`-p` 模式）都能看到明確警告，而不是「以為合規 hook 有在跑、實際上被靜默略過」。

# 功能需求 (FR)
- FR-118-01：啟動或設定（重新）載入時，若 managed settings 中宣告的任一 hook 無法載入，系統必須產生警告，而非靜默略過。
- FR-118-02：互動模式下，警告必須出現在對話中（conversation），使當下使用者可見。
- FR-118-03：非互動主機（`-p`、SDK、headless 執行）必須以適合該主機的方式呈現同一警告（例如 stderr 或結構化輸出中的警告欄位），不得完全靜默。
- FR-118-04：警告內容必須包含：hook 的宣告來源（managed settings 檔案路徑）、hook 的事件類型與識別（如有）、失敗原因（檔案不存在／不可執行／JSON 解析失敗／逾時等類別）。
- FR-118-05：警告不得包含 hook 命令的完整內容或環境變數值（避免洩漏機敏資訊到 transcript／CI log）；顯示事件與來源檔案即可。
- FR-118-06：hooks 載入失敗不得中止啟動；其餘可載入的 hooks 照常生效（fail-visible，而非 fail-closed 整體中止）——除非 managed settings 另行明文要求 fail-closed（見開放問題）。
- FR-118-07：同一批載入失敗在單次啟動中只警告一次（不逐條重複洗版）；設定重載時重新評估並再次警告（若仍失敗）。
- FR-118-08：使用者層與專案層 settings 的 hooks 載入失敗，扱同一警告機制處理，但訊息必須標明來源層級（managed／user／project），以便區分組織政策失效與個人設定錯誤。（changelog 明列 managed；本條為一致性延伸。PM 2026-12-05 裁示：納入，backlog 已備註；驗收時仍可裁示收窄。）

# 現況（ommd 缺口）
- 「找不到執行檔／不可執行」的啟動警告只檢查以 `/` 開頭的執行檔（`settings/hook_shape.rs`）。相對路徑、`bash /path` 寫法的腳本不存在時，啟動不警告。PM 於 SA-127 驗收裁決不改：其他寫法須解析 shell 命令與執行期目錄，無法可靠判定。此限制要寫進 `docs/usage.md`。

# 非功能需求
- NFR-118-01：警告產生不需要網路；不得因警告路徑而阻塞啟動超過 100 ms。
- NFR-118-02：警告文字須為可機器解析的固定前綴或結構化欄位（供 CI 擷取），同時保持人類可讀。
- NFR-118-03：警告不得改變 hook 的執行順序或去重語義。

# 驗收條件（可測試）
- AC-118-01：managed settings 中宣告一個 hook，執行檔以絕對路徑指向不存在的腳本，啟動後對話中出現警告，指明 managed settings 檔案路徑與失敗原因類別。對照：同一腳本改為存在且可執行 → 沒有警告。相對路徑與 `bash /path` 寫法不在本條範圍（見現況）。
- AC-118-02：同一情境以 `-p` 模式執行，警告出現在 stderr（或約定的結構化輸出欄位），退出碼行為與無 hooks 時一致（不因警告而改變）。
- AC-118-03：managed settings 含一個可載入與一個不可載入的 hook，可載入者正常生效，不可載入者觸發單一警告。
- AC-118-04：警告文字不包含 hook 命令的參數內容與任何環境變數值（以哨兵字串驗證）。
- AC-118-05：修正 managed settings 後重載／重啟，警告消失。
- AC-118-06：user 層 hook 載入失敗時，警告標明來源為 user 層（若 FR-118-08 被接受）或至少不標示為 managed（若 FR-118-08 被裁示收窄）。

# 相依
- REQ-004-hooks（hooks 系統與載入流程）
- REQ-030-hooks（hooks 與系統提示詞自訂）
- REQ-113-preskill-shell-command-hook（fail-closed 語義的對照：本需求為載入期警告，非執行期決策）
- REQ-117-trust-prompt-settings-provenance（同屬「設定來源可見性」主題）
- REQ-011-config-layers（managed/user/project 層級與優先序）

# 建議里程碑
M2 — 安全與可觀測性強化；隨 hooks／managed settings 系統一併交付。

# 開放問題
- changelog 未說明非互動主機的確切輸出通道（stderr vs. 結構化 JSON 欄位 vs. 僅 log 檔）；實作前需對照官方文件或實測確認。
- managed hooks 載入失敗是否應支援 managed 端明文要求 fail-closed（啟動即拒絕）未述明；本 REQ 預設僅警告。
- 警告在多次 hook 失敗時的彙總粒度（每 hook 一則 vs. 一則彙總）未述明。
- 「Claude Desktop」為獨立產品；oh-my-moda 對應的非互動面為 `-p`／SDK，映射關係需在實作前確認。
- 警告是否應納入 OTel／結構化日誌事件未述明。

# 變更紀錄
- 2026-12-31：依 SA-127 驗收的 PM 裁決，新增現況（啟動檢查只看以 `/` 開頭的執行檔），AC-118-01 限定絕對路徑並補對照。
