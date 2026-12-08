# 功能說明
ommd 必須實作 agent-prompt 子命令，允許使用者透過名稱或標籤向特定代理發送提示詞，而不需啟動新會話或切換上下文。此功能使得 oh-my-moda 能夠支援更細粒度的代理間通訊模式，類似於 Claude Code 的 agent-prompt 功能。

# Claude Code 行為（含來源）
Claude Code 提供了 agent-prompt 子命令，允許使用者向現有的代理發送提示詞：
- `agent-prompt <agent-name-or-label> <prompt>`：向指定代理發送提示詞並取得回應【來源: ommd --help】
- 支援透過代理名稱或標籤來指定目標代理
- 回應會在當前會話中顯示，但不會修改主會話的對話歷史
- 需要目標代理先前已透過 `--agent` 或 `--agents` 參數載入或創建

# 使用者故事
作為 oh-my-moda 項目的開發者，我希望能夠向特定代理發送提示詞以取得專門的回應，而不影響主會話的狀態。這樣我就能在需要專業知識時諮詢特定領域的代理，例如讓程式審查代理檢查程式碼或讓安全代理檢查潛在威脅。

# 功能需求 (FR)
- **FR-217-01**：ommd 必須提供 `agent-prompt` 子命令，接受代理名稱或標籤以及提示詞作為參數
- **FR-217-02**：執行 `agent-prompt` 時，必須向指定代理發送提示詞並取得其回應
- **FR-217-03**：代理標識必須支援名稱（透過 `--agent` 指定）和標籤（透過自定義代理載入時的標籤）
- **FR-217-04**：`agent-prompt` 的回應必須在當前會話中顯示，但不會被加入主會話的對話歷史
- **FR-217-05**：如果指定的代理不存在或未載入，`agent-prompt` 必須返回明確的錯誤訊息
- **FR-217-06**：`agent-prompt` 必須尊重目標代理的工具可用性設定和權限規則

# 非功能需求 (NFR)
- **NFR-217-01**：`agent-prompt` 命令的執行延遲不得超過 500ms（不包括模型推理時間）
- **NFR-217-02**：該功能必須與現有的 subagent 和 agent teams 功能相容
- **NFR-217-03**：不得因使用 `agent-prompt` 而洩漏任何代理的內部狀態或會話資料

# 驗收條件（可測試）
- **AC-217-01**：執行 `ommd agent-prompt reviewer "檢查這段程式碼是否有漏洞"` 時（假設 reviewer 代理已載入），系統必須顯示 reviewer 代理的回應
- **AC-217-02**：執行 `ommd agent-prompt nonexistent "test"` 時，系統必須返回錯誤訊息表明指定的代理不存在
- **AC-217-03**：`agent-prompt` 的回應不得被加入 `ommd memory` 或主會話的對話歷史中
- **AC-217-04**：`agent-prompt` 必須支援透過代理名稱和標籤兩種方式指定目標代理
- **AC-217-05**：`cargo test --workspace` 必須全綠

# 相依
- REQ-006-subagents（subagent 機制）
- REQ-014-custom-agents（自定義代理載入）
- REQ-035-agent（--agent 和 --agents 參數）
- REQ-158-agent-teams（agent teams 功能，如果使用的話）

# 開放問題
- OQ-1：agent-prompt 的回應應該如何格式化？是應該保持原始回應格式，還是應該添加一些標識來區分它來自特定代理？
- OQ-2：是否應該允許 agent-prompt 存取和修改目標代理的內部狀態？
- OQ-3：agent-prompt 應該有什麼樣的權限檢查機制？

# 建議里程碑
M2 — 核心代理通訊功能；可與 REQ-006、REQ-014、REQ-035 同批交付；實際排程由 PM 決定。

# 變更紀錄
- 2026-12-06：初始版本，根據研究 Claude Code agent-prompt 功能並識別 oh-my-moda 缺失的對應 REQ 檔案而撰寫。