# 功能描述
**狀態：作廢（PM 2027-01-01）。** Claude Code 已移除 `SendFeedback` 工具與草稿佇列（sa f441b9fd5），不實作；下文僅供查閱。
`SendFeedback` 工具允許用戶在會話中遇到問題時起草回饋報告，供使用者在 `/feedback` 檢閱後送出；可用 `feedbackDrafts` 設定關閉此功能。

# Claude Code 行為（來源）
Claude Code 2.1.247 changelog：
> 新增 `SendFeedback` 工具——會話中出問題時 Claude 可起草回饋報告，供使用者在 `/feedback` 檢閱後送出；可用 `feedbackDrafts` 設定關閉。

# 使用者故事
作為用戶，當我在使用 ommd 時遇到問題或有改進建議時，我希望能夠輕鬆地起草一份回饋報告，而不需要離開當前的工作流程。這份回饋草稿應該包含足夠的上下文資訊，以便維護團隊能夠理解和重現問題，我可以在方便時檢閱這份草稿並決定是否正式送出。

# 功能需求 (FR)
- FR-150-01：ommd 必须实现 `SendFeedback` 工具，允許在會話中起草回饋報告。
- FR-150-02：起草的回饋報告必須包含足夠的會話上下文資訊，以便維護團隊理解問題。
- FR-150-03：用戶必須能夠在 `/feedback` 介面中檢閱他們起草的回饋報告。
- FR-150-04：用戶必須能夠在檢閱後決定是否正式送出回饋報告。
- FR-150-05：ommd 必须提供 `feedbackDrafts` 設定來允許用戶關閉回饋草稿功能。
- FR-150-06：當 `feedbackDrafts` 設定為關閉時，`SendFeedback` 工具應該不可用或不應該產生草稿。

# 非功能需求
- NFR-150-01：起草回饋報告的過程應該簡單直觀，不應該顯著干擾用戶的主要工作流程。
- NFR-150-02：回饋草稿應該適當地保存和管理，避免佔用過多的儲存空間或造成混亂。
- NFR-150-03：該功能應該尊重用戶的隱私，不應該未經授權就收集或傳送個人資料。

# 驗收條件（可測試）
- AC-150-01：執行 `SendFeedback` 工具後，應該能夠看到一個回饋草稿編輯介面或收到確認草稿已經起草的通知。
- AC-150-02：起草的回饋草稿應該包含當前會話的相關上下文資訊（如時間戳、可能的錯誤訊息、使用者操作歷史等）。
- AC-150-03：用戶應該能夠訪問 `/feedback` 介面並看到他們起草的回饋草稿列表。
- AC-150-04：用戶應該能夠選擇一份草稿進行檢閱，並提供編輯或確認送出的選項。
- AC-150-05：當用戶確認送出一份回饋草稿時，系統應該處理該草稿並將其發送到適當的回饋接收端點。
- AC-150-06：設置 `feedbackDrafts: false` 後，嘗試使用 `SendFeedback` 工具應該得到適當的禁用提示或錯誤訊息。
- AC-150-07：設置 `feedbackDrafts: true` 時，`SendFeedback` 工具應該正常運作並能夠起草回饋報告。

# 開放問題（待確認，不自行決定）
- 回饋草稿應該包含哪些具體的會話上下文資訊？
- 回饋草稿的保存位置和格式應該是什麼？
- 用戶介面中應該如何最好地呈現回饋草稿的列表和檢閱功能？
- 正式送出回饋報告的具體機制是什麼（發送到郵件、 issue 追蹤系統，還是其他方式）？
- 應該如何處理回饋草稿的版本控制或編輯歷史？
- 是否應該提供自動包含常見問題資訊的功能（如系統版本、配置資訊等）？

# 依賴
- 可能需要基礎的會話管理和資訊收集功能
- 可能需要介面或命令來訪問 `/feedback` 功能

# 建議里程碑
M2 — 範圍聚焦於具體工具的實作，依賴現有會話和介面系統；實際排程由PM依backlog決定。

# 變更紀錄
- 2026-12-06：初始版本，根據Claude Code changelog撰寫。

# 上游已移除（sa 2027-01-01，SA-151）

- 官方 tools-reference：「Claude-drafted feedback was removed on December 7, 2026, along with its SendFeedback tool, draft cards, and `/feedback` queue.」`/feedback` 改由使用者自己撰寫；舊草稿留在 `~/.claude/feedback/drafts/`，依 `cleanupPeriodDays` 清理。
- CC 2.1.358 實測（`docs/architecture/SA-151/`，API 金鑰、自訂 base URL、斷網）：`-p` 工具清單無 `SendFeedback`（開關 `CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC` 與 `feedbackDrafts` 各值皆同），呼叫回「No such tool available」。設定鍵 `feedbackDrafts` 仍接受 `notify`／`quiet`／`off`；其他值使整份 settings 檔不載入。
- **建議（待 pm 裁決）：** 本 REQ 整份作廢、SA-151 關閉（對標 CC＝不做）；`/feedback` 另依 CC 現行行為處理。
