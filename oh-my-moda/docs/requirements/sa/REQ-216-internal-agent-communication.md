# 功能說明
ommd 必須使用其原生代理通訊功能（subagents、SendMessage/ListAgents、agent teams 等）來取代目前以 Herdr 為基礎的內部工作流程通訊機制。此功能使得 oh-my-moda 項目能夠自我-hosting（self-hosting），即使用 ommd 本身的代理功能來協調其內部角色（lead、swe-N、pm、platform、qa、sa、triage、coordinator）之間的工作分配和狀態更新。

# Claude Code 行為（含來源）
Claude Code 提供了豐富的代理間通訊機制：
- Subagents（背景代理）：透過 `--agent` 和 `--agents` 選項創建和管理背景代理執行特定任務【來源: claude --help】
- SendMessage／ListAgents：跨會話訊息功能允許在不同的 Claude Code 會話之間發送訊息和列出可用的會話【來源: https://code.claude.com/docs/en/changelog】
- Agent teams：實驗性功能允許單一 lead 會話協調多個獨立 teammate，具備雙向通訊、共享任務清單、mailbox 自動送達等【來源: https://code.claude.com/docs/en/agent-teams.md】

# 使用者故事
作為 oh-my-moda 項目的開發者，我希望項目的內部工作流程能夠使用 ommd 原生的代理通訊功能，而不是依賴外部工具如 Herdr。這樣一來，oh-my-moda 就能真正展示 ommd 作為一個代理助手的能力，並減少對外部依賴的複雜度。

# 功能需求 (FR)
- FR-216-01：oh-my-moda 的內部角色（lead、swe-N、pm、platform、qa、sa、triage、coordinator）必須透過 ommd 的原生代理功能進行通訊，而不是使用 Herdr。
- FR-216-02：角色間的工作分配（派工）必須使用 ommd 的 Agent 工具創建專門的 subagent 來處理特定任務，或使用 SendMessage 向現有的角色代理發送任務指示。
- FR-216-03：狀態更新和進度報告必須使用 ommd 的代理通訊機制（如 subagent 結果回傳、SendMessage 通知或共享任務清單更新）。
- FR-216-04：交接單（handoff files）的創建和管理必須透過 ommd 的代理功能來完成，而不是依賴手動檔案操作或 Herdr 觸發。
- FR-216-05：當使用 agent teams 時，lead 角色必須能夠創建 teammate 來代表不同的工作角色（swe-N、pm 等），並利用共享任務清單和 mailbox 進行協調。
- FR-216-06：所有內部通訊必須保持與現有 AGENTS.md 工作流程相容的語義，但實作方式必須從 Herdr 遷移至 ommd 原生功能。

# 非功能需求 (NFR)
- NFR-216-01：遷移至 ommd 原生代理通訊不得增加內部通訊的延遲。
- NFR-216-02：遷移過程必須保持向後相容性，以便於逐步遷移。
- NFR-216-03：所有內部通訊必須適當地進行序列化和反序列化，以保持資料完整性。
- NFR-216-04：該功能必須尊重用戶的隱私和安全設定，不得未經授權就訪問或傳送訊息。

# 驗收條件（可測試）
- AC-216-01：在 oh-my-moda 內部角色間的一次完整工作循環中（例如：lead 分配任務給 swe-N、swe-N 完成工作並回報、lead 驗收），所有通訊必須透過 ommd 的原生代理功能進行，而不使用 Herdr。
- AC-216-02：派工訊息必須透過 ommd 的 Agent 工具創建 subagent 或使用 SendMessage 發送，而不是使用 `herdr agent prompt`。
- AC-216-03：工作完成回報必須透過 subagent 結果回傳或 SendMessage 通知，而不是創建 handoff 檔案並依賴 Herdr 觸發。
- AC-216-04：交接單的創建必須透過 ommd 的代理功能（如 Write 工具）來完成，而不是手動編輯檔案。
- AC-216-05：當使用 agent teams 時，lead 必須能夠查看所有 teammate 的狀態並透過共享任務清單分配工作。

# 相依
- REQ-006-subagents（subagent 機制）
- REQ-035-agent（--agent 和 --agents 參數）
- REQ-140-cross-session-messaging（SendMessage/ListAgents）
- REQ-148-cross-session-messaging（重複，但保持相容）
- REQ-158-agent-teams（agent teams 功能）
- REQ-084-agent-view（agent view 用於監控）
- REQ-195-task-tracking（任務追蹤工具，如果使用的話）

# 開放問題
- OQ-1：在遷移期間，應該保留哪些 Herdr 功能作為備援機制？
- OQ-2：應該優先使用 subagents 仍是 SendMessage/ListAgents 進行內部角色通訊？
- OQ-3：agent teams 是否適合用於 oh-my-moda 的內部工作流程，還是應該專注於 subagents 和直接訊息？
- OQ-4：如何處理需要跨機器通訊的情況（如果 oh-my-moda 未來需要分佈式部署）？
- OQ-5：遷移到 ommd 原生代理通訊對效能和資源使用的影響是多少？

# 建議里程碑
M3 — 此功能涉及內部工作流程的根本改變，需要仔細規劃和逐步實作。實際排程由 PM 決定。

# 變更紀錄
- 2026-12-06：初始版本，根據研究 Claude Code 代理通訊機制並識別 oh-my-moda 內部工作流程中未利用 ommd 原生功能的gap而撰寫。