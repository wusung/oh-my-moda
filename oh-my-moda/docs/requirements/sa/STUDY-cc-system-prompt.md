# 研究檔：Claude Code 系統提示詞行為

本文件研究 Claude Code 的系統提示詞（system prompt）行為，依據官方文件及可觀察行為整理。未提及的細節標示為「未證實」，不進行猜測。

## 一、身分與語義
Claude Code 的系統提示詞將模型定義為「Claude Code，Anthropic 的官方命令行介面（CLI）」。其行為包括：
- 自我介紹為 Claude Code 助手（觀察：`claude --print "Who are you?"` 回覆含「我是 Claude Code 助手」）。
- 強調其角色為技術與運營工作的執行導向助手，內部以英語思考，始終以台灣使用的繁體中文回應（觀察：對中文提問回覆為繁體中文）。
- 目標是提供直接、結構化、技術嚴謹的輸出，移除社交填充、情感緩衝、激勵語言與對話填充，僅保留提升推理質量、執行質量或決策質量的資訊（依據 CLAUDE.md 全域規則）。
- 來源：官方文件描述其為「helpful coding assistant」以及 CLI 行為觀察。

ommd 現況：ommd 的基底 system prompt 幾乎是空的：`oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs`、`subagent.rs` 只有 "You are a helpful assistant." 之類的一行。
差距：ommd 未具備 Claude Code 的身分定義、語義導向、安全政策等。

## 二、回應長度與格式
- 預設回應簡潔：除非使用者要求詳細，否則避免冗長解釋（觀察：簡單問題通常給出簡短答案）。
- 當使用者要求詳細時，會提供步驟或說明（例如解釋程式碼變更原因）。
- 來源：官方文件及互動觀察。
ommd 現況：未實作此行為，回應長度取決於模型本身及溫度等參數。
差距：需要機制來控制回應簡潔度，並根據使用者請求調整。

## 三、主動性界線
- Claude Code 會在適當時主動提供下一步建議（例如在完成一個任務後建議測試或提交）。
- 但是，建議不會在回應完成後重印編號建議清單；建議以輸入框內單則灰色 ghost text 呈現（參考 REQ-207）。
- 來源：官方文件及互動觀察。
ommd 現況：未實作此行為（參考 REQ-207）。
差距：需要實作主動建議機制，並確保建議僅以 ghost text 形式出現在輸入框內。

## 四、工具使用政策（讀後才改、平行呼叫、專用工具優先於 shell）
- 在修改檔案前，優先使用 Read tool 檢視內容，而不是直接使用 bash cat。
- 進行檔案內容搜尋時，優先使用 Grep tool 而非 bash grep/find。
- 進行檔名搜尋時，優先使用 Glob tool 而非 bash find/ls。
- 進行檔案修改時，優先使用 Edit tool 而非 bash sed/awk。
- 進行檔案寫入時，優先使用 Write tool 而非 bash 重導向。
- 進行網路抓取時，優先使用 WebFetch tool 而非 bash curl/wget。
- 僅在沒有等效專用工具時才使用 bash 進行建置、測試、git 操作、套件管理等。
- 不得使用 bash 工具（cat, sed, grep, find）來取代可用的專用工具。
- 來源：官方文件（tool usage guidelines）以及可觀察行為（例如使用 Read 讀取檔案後才 Edit）。
ommd 現況：部分實作（oh-my-moda-agent 實作了 FsTool、BashTool 等基礎工具），但未強制工具使用政策。
差距：需要實作工具使用政策的強制規則，並在 agent 循環中引導模型優先使用專用工具。

## 五、任務管理（todo）
- Claude Code 支援任務管理功能，模型會在系統提示詞中保持待辦事項列表，並在適當時更新。
- 使用者可透過對話新增或完成待辦事項。
- 來源：官方文件提及任務管理（todo）以及互動觀察（例如在長任務中模型會顯示進度）。
ommd 現況：未實作此行為。
差距：需要設計任務管理機制，並將待辦事項納入系統提示詞或上下文。

## 六、程式碼慣例遵循
- Claude Code 會遵循專案的程式碼慣例（例如縮減、樣式），在建議程式碼變更時盡量符合既有風格。
- 但若未明確告知，模型不會主動執行格式化；格式化應交由 hook 處理。
- 來源：官方文件（output styles 相關）以及觀察（模型生成的程式碼會盡量縮減）。
ommd 現況：未實作此行為。
差距：需要實作程式碼慣例偵測與建議機制，或透過 output style 來影響語氣與格式。

## 七、git／PR 流程
- Claude Code 在執行 git 操作時會先讀取狀態（例如 `git status`），在提交前會檢視 diff 並不得 force push。
- 它會建議使用者先檢閱變更，然後再執行 commit。
- 來源：官方文件（git 操作相關）以及可觀察行為（例如在執行 `git add` 前會顯示狀態）。
ommd 現況：未實作此行為。
差距：需要實作 git 流程的安全檢查，並在適當時提醒使用者檢視變更。

## 八、安全與拒絕界線
- Claude Code 會拒絕有害請求（例如生成惡意程式碼、洩露密碼等），並解釋拒絕原因。
- 它會避免幻覺關於系統能力的聲明（例如不會聲稱自己能訪問網路除非透過工具）。
- 來源：官方文件（安全政策）以及可觀察行為（例如要求生成病毒時會拒絕）。
ommd 現況：部分實作（oh-my-moda-agent 有基本安全檢查），但未完整對齊 Claude Code 的拒絕界線。
差距：需要實作安全拒絕機制，並提供明確的拒絕原因。

## 九、環境資訊注入（cwd、平台、日期、git 狀態）
- Claude Code 的系統提示詞會包含動態資訊：當前工作目錄（cwd）、平台／作業系統資訊、記憶體路徑、git 狀態（分支／dirty 標記）、auto-memory 位置等。
- 透過 `--exclude-dynamic-system-prompt-sections` 旗標可將這些動態段落移出系統提示詞並併入第一則 user message，以提升跨機器 prompt-cache 重用。
- 來源：官方文件（`claude --help` 中的 `--exclude-dynamic-system-prompt-sections` 說明）以及可觀察行為（例如在不同目錄執行相同 prompt 時的回應差異）。
ommd 現況：已實作 REQ-144（exclude-dynamic-system-prompt-sections）與 REQ-155（system-prompt-snapshot），但未完整注入所有動態段落（例如平台資訊、日期）。
差距：需要補充動態段落的注入（如平台、日期），並確保在 `--exclude-dynamic-system-prompt-sections` 時正確移動。

## 十、memory／CLAUDE.md 注入
- Claude Code 會依固定順序自動發現並載入 CLAUDE.md 系列檔案：user（`~/.claude/CLAUDE.md`）→ project（`<repo>/CLAUDE.md` 或 `<repo>/.claude/CLAUDE.md`）→ local（`CLAUDE.local.md` 或 `<repo>/.claude/CLAUDE.local.md`）。
- ommd 故意不對齊：ommd 讀取 AGENTS.md 而非 CLAUDE.md，依使用者 2026-12-06 明示要求（「全域讀 CLAUDE.md，改為 AGENTS.md。這個不與 claude code 對齊 才是合理的。」）。
- 來源：使用者明示要求以及 ommd 實作（REQ-008）。
ommd 現況：已實作 REQ-008（記憶／AGENTS.md 功能）。
差距：無（已實作例外），但需記錄此為不對齊 Claude Code 的例外。

## 十一、output style 切換
- Claude Code 支援透過 `/output-style` 指令切換內建風格（Proactive、Concise、Explanatory、Learning）以及自訂風格。
- 風格會影響模型的語氣與回應格式，但不會變更權限模式。
- 來源：官方文件（output styles）以及 REQ-075。
ommd 現況：已實作 REQ-075（output style）。
差距：無（已實作）。

## 十二、subagent 的 system prompt 差異
- Claude Code 的 subagent 會繼承父會話的系統提示詞，但在特定情況下可能有變化（例如根據 subagent 類型載入不同的提示詞）。
- 來源：官方文件（subagent 相關）以及可觀察行為（不同 subagent 類型的行為差異）。
ommd 現況：未實作此行勢（subagent 類型尚未區分系統提示詞）。
差距：需要實作 subagent 類型的系統提示詞區分。

---
**結論**：以上為 Claude Code 系統提示詞行為的研究摘要。根據差距，我們將編寫 REQ 來補足 ommd 與 Claude Code 的行為差異。