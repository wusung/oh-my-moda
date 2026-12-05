# 功能描述
新增 `Interrupt` hook event：當一個進行中的 turn 被中斷時觸發，並在事件 payload 中標明是由「人」、「另一個 session」或「系統」停止。此事件讓自動化流程能區分使用者主動中止、跨 session 的停止操作，以及系統限制／逾時／安全機制造成的中斷，並據此採取不同處置（例如保留 partial diff、通知、清理背景工作或重試）。

# Claude Code 行為（含來源）
- Claude Code 2.1.335（2026-12-03）changelog：Added an `Interrupt` hook event that fires when a turn is interrupted and says whether a person, another session or the system stopped it。
- 來源：`https://code.claude.com/docs/en/changelog`（2026-12-05 取得；僅列出可驗證行為，未文件化的 payload 欄位名不臆測）。

# 使用者故事
作為建置在 oh-my-moda 上的自動化流程維護者，我希望在 turn 被中斷時收到帶有「誰觸發中斷」的 hook 事件，以便在人類按 Esc、另一個 session 停止背景工作、或系統因限制中止時，能分別採取正確的清理、記錄與重試策略，而不是把所有中斷都當成一般失敗。

# 功能需求 (FR)
- FR-109-01：系統必須提供 hook event 名稱 `Interrupt`，可在 hooks 設定中註冊，支援與其他 hook event 相同的 command／prompt／http 類型（依 oh-my-moda hooks 實作模型）。
- FR-109-02：當一個進行中的 turn 被中斷時，系統必須觸發 `Interrupt` hook；正常完成、模型自行結束回合、或尚未開始的 queued 項目不得觸發此事件。
- FR-109-03：`Interrupt` payload 必須包含可機器判讀的中斷來源欄位，值域為 `person`、`session`、`system` 三者之一；欄位名稱必須穩定並寫入文件與 schema。
- FR-109-04：當中斷來源為 `person` 時，payload 應盡可能包含觸發管道（如 keyboard、UI button、signal）；若無法可靠取得則留空，不得猜測。
- FR-109-05：當中斷來源為 `session` 時，payload 應包含來源 session 的識別資訊（session id 或可關聯的名稱）；若來源不可得則以 `unknown` 明示，不得偽造。
- FR-109-06：當中斷來源為 `system` 時，payload 應包含系統原因類別（如 timeout、policy、resource-limit、shutdown），分類不明時使用 `unknown`。
- FR-109-07：`Interrupt` hook 預設不得改變中斷結果（中斷仍然發生）；若 hook 失敗，系統必須記錄錯誤並繼續完成中斷流程，不得因 hook 失敗而恢復已被使用者中止的 turn。
- FR-109-08：`Interrupt` 事件必須出現在 hook 文件、`ommd hooks --help`（或等效說明）與 hook schema/型別定義中，且與 `Stop`／其他結束類事件的差異需明列。

# 非功能需求
- NFR-109-01：`Interrupt` hook 的觸發延遲不得明顯拖慢中斷流程；hook 執行逾時必須有上限，且不得阻塞資源清理完成。
- NFR-109-02：payload 中的 session 識別資訊不得包含 prompt、檔案內容、token 或其他敏感內容；只傳遞必要的關聯識別。
- NFR-109-03：事件與欄位必須有向後相容策略；新增欄位不得破壞既有 `onInterrupt` 消費者。
- NFR-109-04：所有 `Interrupt` 事件必須可在 debug log 中以單一事件類別檢索。

# 驗收條件（可測試）
- AC-109-01：註冊一個記錄型 `Interrupt` hook；在進行中的 turn 由使用者按 Esc 中斷後，hook 被呼叫一次，payload 中斷來源為 `person`。
- AC-109-02：在同一 session 建立子／背景工作，由另一個 session 停止該背景工作後，被中斷的 turn 觸發 `Interrupt`，payload 中斷來源為 `session`，且含可關聯的 session id 或 `unknown`。
- AC-109-03：以系統限制（如測試用 timeout）中斷 turn 後，`Interrupt` 被觸發且來源為 `system`，payload 含原因類別或 `unknown`。
- AC-109-04：正常完成的 turn 不觸發 `Interrupt`；已排隊但尚未開始的工作被取消時不觸發，除非該工作已實際開始並被中斷。
- AC-109-05：`Interrupt` hook 腳本以非零碼結束時，turn 仍維持中斷狀態，錯誤被記錄，且資源清理（子程序終止、鎖釋放）照常完成。
- AC-109-06：`ommd hooks --help`（或等效說明）列出 `Interrupt`，文件包含 payload 範例與 `person`／`session`／`system` 語義。

# 相依
- REQ-004-hooks（hooks 系統基礎能力）
- REQ-030-hooks（hooks 與系統提示詞／事件整合）
- REQ-003-slash-commands（若以斜線命令或設定檔註冊 hooks 的呈現層）
- 背景／遠端 session 停止語義：REQ-062-background-session-commands、REQ-084-agent-view（如已實作）

# 建議里程碑
M2 — 屬於 hooks 自動化能力的增量，待 hooks 系統骨架完成後實作。

# 開放問題
- Claude Code 實際 payload 的欄位名稱為何？（changelog 僅說明「說明由誰停止」，未公開 schema；實作前需以 `--debug` 或官方 schema 確認，若無法取得則採穩定自訂欄位並記錄差異。）
- `Interrupt` 與既有 `Stop` hook 的觸發順序為何？是否在 `Stop` 之前、之後或取代之？
- 由系統因額度／政策中止時，`system` 的 reason taxonomy 應如何與 `/usage`、`/status` 的限制原因對齊？
- 遠端控制（Remote Control）或背景 session 發起的停止，是否一律歸類為 `session`？
