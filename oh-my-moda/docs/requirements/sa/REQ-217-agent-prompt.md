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
- **FR-217-03**：以名稱或標籤指定代理。**標籤指代理名稱的部分比對**（PM 2026-12-23），不是代理定義的欄位；定義中的 `label` 欄位不參與比對。依序採用第一個成立的規則：
  1. 名稱完全相同（區分大小寫）；
  2. 名稱相同但不分大小寫，且只有一個；
  3. 名稱包含該字串（不分大小寫），且只有一個。
  - 同時符合多個時不得自行挑選：不送出請求，結束碼 1，stderr 說明不明確並列出所有符合的名稱。空字串視為缺少參數。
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
- **AC-217-04**：`agent-prompt` 必須支援透過代理名稱和標籤兩種方式指定目標代理：載入 `sec-auditor` 時，`agent-prompt sec-auditor` 與 `agent-prompt AUDIT` 送出的請求都含該代理的 prompt。另載入 `code-auditor` 後，`agent-prompt audit` → 結束碼 1，列出兩個名稱，沒有送出請求；`agent-prompt sec-auditor` 仍成功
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
- 2026-12-23：依 PM 裁決（/home/ubuntu/Workspace/oh-my-moda/handoff/V080-spec-clarify-sa.md 第 10 項）定義標籤為名稱的部分比對，並定出多個符合時的行為。現行產品已拒絕多個符合的情況，但訊息是 `agent not found`，需改為列出符合的名稱。另查證：CC 2.1.356 的 `claude --help` 沒有 `agent-prompt`，上文「Claude Code 行為」的來源其實是 `ommd --help`，此命令為 ommd 自有功能。
