# 功能說明
Claude Code 2.1.337 起，`claude -p` 與 SDK 執行在「auto mode 無法核實某個動作」時，必須以失敗結束本次執行：結果的 `is_error` 為 `true`，行程退出碼為 `1`；可用環境變數 `CLAUDE_CODE_DISABLE_UNCHECKED_ACTIONS_ERROR=1` 退回舊行為。本 REQ 規範 ommd 在 `-p`／SDK 非互動執行下的對應行為，作為 headless 呼叫端（CI、腳本、上層 harness）可依賴的失敗語義。

# Claude Code 行為（來源）
Claude Code 2.1.337（2026-12-04）changelog，Changed 節，逐字原文：

> Changed `claude -p` and SDK runs to end with `is_error: true` and exit 1 when auto mode could not check an action; set `CLAUDE_CODE_DISABLE_UNCHECKED_ACTIONS_ERROR=1` to opt out

【來源: https://code.claude.com/docs/en/changelog（2.1.337, 2026-12-04）】

補充脈絡（不改寫來源語意）：auto mode 是權限模式之一（見 REQ-002／REQ-067），由 auto mode 的安全檢查決定動作是否放行。「could not check an action」指檢查本身無法完成或未給出結論（例如檢查不可用或被拒絕），而非「檢查後判定不允許」。現有 REQ（REQ-012 非互動模式、REQ-031 輸入/輸出格式）均未規範此失敗語義。

# 使用者故事
作為以腳本或 SDK 呼叫 ommd 的開發者，我希望當 headless 執行遇到 auto mode 無法核實的動作時收到明確失敗（`is_error: true`＋退出碼 1），以便 CI 能正確判紅、上層 harness 不會把「未經核實卻放行」誤判為成功。

# 功能需求 (FR)
- FR-124-01：在非互動執行（`ommd -p` 與 SDK 驅動的執行）且 auto mode 生效時，若 auto mode 無法核實某個工具動作，本次執行必須以失敗結束：輸出結果的 `is_error` 為 `true`，且行程退出碼為 `1`。
- FR-124-02：環境變數 `CLAUDE_CODE_DISABLE_UNCHECKED_ACTIONS_ERROR=1` 必須停用本規則：此情況下不因「無法核實」強制 `is_error: true`／退出碼 1，退回先前行為。
- FR-124-03：本規則僅適用於 `-p`／SDK 非互動路徑；互動式會話不得因本規則被強制結束，維持原有的互動式處理（提示或拒絕）。
- FR-124-04：此失敗必須可與一般成功路徑區分；輸出中必須帶出「因 auto mode 無法核實而終止」的可辨識訊號（例如專屬錯誤類別或訊息），不得僅以籠統的模型錯誤帶過。（具體字串與欄位名為待確認項，見下。）
- FR-124-05：未啟用 auto mode（預設 permission mode）時，本規則不觸發；退出碼與錯誤語義沿用既有定義（REQ-012／REQ-031）。

# 非功能需求
- NFR-124-01：退出碼 1 的語意必須穩定，供 CI 與腳本作為確定性判據，不得隨輸出格式改變而改變。
- NFR-124-02：本規則不得引入額外網路請求；判定依據為 auto mode 檢查的既有結果。
- NFR-124-03：本規則不影響已輸出的 partial/streaming 訊息，僅影響終止狀態（exit code）與結果信封（envelope）的 `is_error` 欄位。

# 驗收條件（可測試）
- AC-124-01：auto mode 開啟，且 auto mode 對某工具動作回「無法核實」→ 執行 `ommd -p "<觸發該動作的 prompt>"`，退出碼為 1，且結果（`--output-format json`）`is_error` 為 `true`。
- AC-124-02：同上情境設定 `CLAUDE_CODE_DISABLE_UNCHECKED_ACTIONS_ERROR=1` → 不因本規則退出 1（退出碼依既有語意）。
- AC-124-03：互動模式同一情境 → 不被強制結束；行為與 auto mode 既有互動語意一致。
- AC-124-04：預設 permission mode（auto mode 未啟用）下，「無法核實」的情境不套用本規則的退出碼。
- AC-124-05：`--output-format text` 與 `--output-format json` 兩種輸出下，AC-124-01 的退出碼一致為 1。

# 開放問題（待確認，不自行決定）
- `is_error: true` 時 stream-json 的 `result` 事件實際欄位（subtype／error 子型別／message 內容）為何？來源僅保證 `is_error: true` 與 exit 1。
- "could not check an action" 的判定邊界：檢查逾時、檢查服務不可用、檢查被拒絕是否皆歸同一類？是否涵蓋 SDK `canUseTool` 回傳 allow 但 check 失敗等混合路徑？
- `CLAUDE_CODE_DISABLE_UNCHECKED_ACTIONS_ERROR` 的真值判斷（僅 `=1`？接受 `true`／非零？）。
- 本規則對 `--output-format stream-json` 中途事件序列的唯一保證為何（是否仍保證 `result` 事件送達）。
- ommd 尚未實作 auto mode（REQ-067 為子命令工具）；本 REQ 依賴 auto mode 本身落地後方可驗收，里程碑因此標 M2。

# 相依
- REQ-012-non-interactive.md（`-p`／非互動模式本體）
- REQ-031-io-format.md（`--output-format` 與結果信封）
- REQ-002-permission-mode.md（permission mode 機制）
- REQ-067-auto-mode-command.md（auto mode 規則設定；本 REQ 為其執行期失敗語義）
- REQ-043-permission-prompts.md（權限詢問路徑）

# 建議里程碑
M2 — 依附 auto mode 落地；屬 headless/SDK 契約的一部分，不單獨先行。
