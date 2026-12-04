# 功能說明
`--agent <agent>` 與 `--agents <json>` 參數讓使用者在會話啟動時指定或載入自訂代理（Agent），覆寫預設代理設定。此功能支援在同一 CLI 執行中切換不同任務導向的 agent，並可透過 JSON 定義多個代理類型與其 prompt、工具清單及隔離模式。

# Claude Code 行為（來源）
基於 `claude --help` 顯示的選項：
- `--agent <agent>`：為目前會話指定單一代理名稱（會覆寫 `agent` 設定）。
- `--agents <json>`：接受 JSON 串或檔案路徑，定義一組或多組代理類型，包含名稱、描述、提示字串、工具清單、預設隔離模式。【來源: claude --help】

# 使用者故事
作為開發者，我希望能在同一 CLI 執行中切換不同的代理，以適應不同工作流程（例如 code‑review、debug、research），並能透過 JSON 輕鬆擴充自訂代理而不重新編譯程式。

# 功能需求 (FR)
- FR-035-01：系統必須接受 `--agent <agent>` 參數，將指定的代理名稱傳遞給 `Agent` 建構子，取代預設代理。
- FR-035-02：系統必須接受 `--agents <json>` 參數，能解析 JSON 串或檔案路徑，產生 `HashMap<String, AgentType>`，並於啟動時註冊於 `SubagentManager`。
- FR-035-03：若 `--agents` 包含與 `--agent` 相同名稱的代理，`--agent` 指定的代理優先使用該定義。
- FR-035-04：若未提供 `--agent`，預設使用 `default` 代理。
- FR-035-05：在解析失敗或 JSON 格式錯誤時，程式應回報錯誤訊息並退出，避免進入未知狀態。

# 非功能需求 (NFR)
- NFR-035-01：解析與註冊過程不應顯著影響 CLI 啟動時間（≤ 200 ms）。
- NFR-035-02：錯誤訊息須清晰指出錯誤類型與位置，便於使用者修正 JSON。

# 驗收條件（可測試）
- AC-035-01：執行 `ommd --agent demo --agents '{"demo":{"name":"demo","description":"Demo agent","prompt":"You are a demo.","tools":[],"default_isolation":"none"}}' --print "test"` 時，程式顯示 "Agent type: demo" 並進入 REPL（占位），不會因未解析錯誤而退出。
- AC-035-02：提供錯誤 JSON（例如 `{"name":123}`）給 `--agents` 時，程式回報 "Error loading agent definitions: ..." 並退出。
- AC-035-03：未提供 `--agent` 或 `--agents` 時，程式顯示 "Agent type: default"。

# 里程碑建議
- M1：實作 `--agent` 解析與代理選擇邏輯，加入占位回應。
- M2：實作 `--agents` JSON 解析、註冊與錯誤處理。

# 開放問題
- 是否允許 `--agents` 同時載入多個代理且在同一次執行中切換？
- JSON 檔案路徑的安全性與相對路徑解析規則。
