# 功能說明
Claude Code 2.1.319 起新增 `permissions.denyInsteadOfPrompting` 設定：當一次工具呼叫會因權限而卡在互動式提示時，改為直接拒絕該呼叫並讓該回合繼續（而非等待使用者輸入）。此行為適用於終端機工作階段、subagents 與 teammates。本 REQ 規範 ommd 對應的設定與行為。

# Claude Code 行為（來源）
Claude Code 2.1.319（2026-11-06）changelog，Added 節，逐字原文：

> Added `permissions.denyInsteadOfPrompting` setting: a tool call that would wait on a permission prompt is denied and the turn continues, in terminal sessions, subagents and teammates

【來源: https://code.claude.com/docs/en/changelog（2.1.319, 2026-11-06）】

補充脈絡（不改寫來源語意）：
- 來源未規範此設定的預設值、被拒絕呼叫回饋給模型的工具錯誤格式、與既有 `--permission-mode`／auto mode／deny 規則的優先序；皆列為開放問題，不自行發明。
- 來源明訂適用範圍為「terminal sessions, subagents and teammates」；非互動輸出（`-p`/SDK）是否適用未明示，列為開放問題，本 REQ 不預設其適用。

# 使用者故事
作為在無人值守流程（長時間 agent、subagent 平行工作、teammates 協作）中執行 ommd 的開發者，我希望遇到需要權限確認的工具呼叫時直接被拒絕並讓回合繼續，而不是永遠卡在等待輸入，以便自動化流程不會因單一權限提示而凍結。

# 功能需求 (FR)
- FR-128-01：ommd 必須支援設定 `permissions.denyInsteadOfPrompting`（boolean）。未設定時，行為必須與現行版本完全一致（即：會提示的呼叫照常提示）。
- FR-128-02：`permissions.denyInsteadOfPrompting: true` 時，任何「將等待權限提示」的工具呼叫必須被拒絕（不執行），且該回合必須繼續（模型收到工具拒絕結果後繼續推進），不得在該次呼叫上阻塞等待使用者輸入。
- FR-128-03：FR-128-02 的行為必須同時適用於：(a) 頂層終端機工作階段；(b) subagent 工作階段；(c) teammate（平行團隊成員）工作階段。
- FR-128-04：每次因本設定被拒絕的工具呼叫，必須在 transcript／日誌中留下可辨識的記錄（至少含：工具名稱、拒絕原因為 denyInsteadOfPrompting、時間戳），供事後稽核。
- FR-128-05：本設定不得繞過明確的 deny 規則：若呼叫本就在 deny 規則下，照 deny 規則處理；本設定只改寫「會進入提示等待」這一路徑。
- FR-128-06：本設定不得提升權限：被拒絕的呼叫不得以其他路徑（例如 auto mode 的放行判定）重新放行。

# 非功能需求
- NFR-128-01：判定「將等待提示」不得引入額外的模型往返；應由既有權限判定流程直接分流。
- NFR-128-02：拒絕路徑的延遲應與一般權限拒絕同量級（不得新增可感知的固定延遲）。
- NFR-128-03：設定解析錯誤（非 boolean 值）必須在設定載入時明確報錯，不得靜默忽略。

# 驗收條件（可測試）
- AC-128-01：fixture 設定 `permissions.denyInsteadOfPrompting: true`，腳本化一個會觸發權限提示的工具呼叫（如 `manual` 模式下的寫檔），執行至該呼叫：不出現互動提示、該呼叫未執行、回合繼續且模型收到拒絕結果。
- AC-128-02：同 fixture 下由 subagent 發出的同類呼叫：同樣被拒絕、回合繼續。
- AC-128-03：未設定（或設為 false）時，同一腳本會進入既有的提示路徑（行為與現行版本一致）。
- AC-128-04：transcript 中可找到該次拒絕的記錄，且含工具名與拒絕原因。
- AC-128-05：`permissions.denyInsteadOfPrompting: "yes"`（非法型別）→ 設定載入階段報錯，不靜默接受。
- AC-128-06：已存在明確 deny 規則的呼叫：無論本設定為何，結果皆為 deny 規則路徑，不被本設定放行也不被改寫。

# 開放問題（待確認，不自行決定）
- 本設定的預設值（未設定時）上游為何？（本 REQ 只保證「未設定＝現行行為」，不主張上游預設。）
- 拒絕回饋給模型的工具錯誤內容格式為何（是否含固定前綴如 "denied by denyInsteadOfPrompting"）？
- 與 `--permission-mode` 各模式、auto mode、`dontAsk` 的優先序：哪個先判定？（例如 `dontAsk` 本就不會提示，本設定在該模式下應為 no-op。）
- 非互動輸出（`claude -p`／SDK）是否適用？來源僅列 terminal sessions、subagents、teammates。
- teammates 的拒絕是否需要回報 lead／協調者？
- 與 REQ-124（`-p` auto mode 無法核實動作以 `is_error:true` + exit 1 結束）的互動：本設定是否會改變該路徑的行為？

# 相依
- REQ-002-permission-mode.md（權限模式總框架）
- REQ-013-tool-allowlist.md（allow/deny 判定）
- REQ-011-config-layers.md（設定層級與遮蔽，若 ommd 有對應層）
- REQ-067-auto-mode-command.md、REQ-124-print-auto-mode-unchecked-action.md（auto mode 路徑互動）
- REQ-012-non-interactive.md（`-p` 行為邊界，見開放問題）

# 建議里程碑
M2 — 權限系統核心行為的設定化擴充；不依賴新 UI，可獨立落地。
