> **Superseded（PM 2027-01-01）：** 正本是 REQ-140-cross-session-messaging.md，本檔不再作為實作依據。

# 功能描述
跨會話訊息功能（SendMessage／ListAgents）允許在不同的 Claude Code 會話（甚至不同機器上的會話）之間發送訊息和列出可用的會話。

# Claude Code 行為（來源）
Claude Code 2.1.224 起跨會話訊息（SendMessage／ListAgents，macOS／Linux；跨機器「on any of your machines」）；
2.1.224 `crossSessionInbound`／`dialogExpiry` 設定；
2.1.232 `/config`「Dialog expiry」「Messages from your other sessions」列；
2.1.236 `notify_when_idle` 閒置通知；
2.1.248 Bedrock／Vertex／Foundry 與 telemetry 關閉時同機傳訊；
2.1.283 fullscreen 點擊展開截斷訊息；
2.1.328 權限跳過會話之雲端 held-drop 警告；
2.1.332/2.1.333 held 訊息「Always deliver」與逾時未答覆通知。

# 使用者故事
作為經常在多個終端視窗或不同機器上使用 Claude Code 的開發者，我希望能夠在不同的會話之間傳送訊息，這樣我就可以在一個會話中啟動一個長時間運行的任務，然後在另一個會話中檢查其進度或傳送指令，而不需要切換上下文或依賴外部通訊工具。

# 功能需求 (FR)
- FR-148-01：ommd 必须实现 SendMessage 工具，允許將訊息發送到其他會話。
- FR-148-02：ommd 必须实现 ListAgents 工具，允許列出當前用戶在不同機器上的所有可用會話。
- FR-148-03：跨會話訊息功能必須支援 macOS 和 Linux 平台。
- FR-148-04：跨機器訊息功能必須支援「on any of your machines」概念（即同一用戶的不同機器）。
- FR-148-05：ommd 必须提供 `crossSessionInbound` 設定來控制是否允許接收來自其他會話的訊息。
- FR-148-06：ommd 必须提供 `dialogExpiry` 設定來控制未答覆訊息的過期時間。
- FR-148-07：ommd 必须在 `/config` 介面中提供「Dialog expiry」和「Messages from your other sessions」的配置選項。
- FR-148-08：ommd 必须提供 `notify_when_idle` 設定來控制閒置時是否接收通知。
- FR-148-09：當 Bedrock／Vertex／Foundry 和 telemetry 被關閉時，同機傳訊仍應該正常運作。
- FR-148-10：fullscreen 模式下點擊應該能夠展開被截斷的訊息。
- FR-148-11：權限系統必須正確處理會話之間的訊息傳遞，包括 held-drop 警告。
- FR-148-12：held 訊息必須支援「Always deliver」選項和逾時未答覆通知功能。

# 非功能需求
- NFR-148-01：跨會話訊息傳遞應該具有合理的延遲，不應該顯著影響用戶體驗。
- NFR-148-02：訊息傳遞應該是可靠的，在網路臨時中斷時應該能夠自動恢復。
- NFR-148-03：訊息內容應該適當地進行序列化和反序列化，以保持資料完整性。
- NFR-148-04：該功能應該尊重用戶的隱私和安全設定，不應該未經授權就訪問或傳送訊息。

# 驗收條件（可測試）
- AC-148-01：在兩個不同的 ommd 會話中，使用 SendMessage 工具從一個會話發送訊息到另一個會話，第二個會話應該能夠接收到該訊息。
- AC-148-02：執行 ListAgents 工具應該列出當前用戶在本機上的所有可用 ommd 會話。
- AC-148-03：在有多台機器的環境中，ListAgents 工具應該能夠列出當前用戶在不同機器上的 ommd 會話（如果配置允許的話）。
- AC-148-04：設置 `crossSessionInbound: false` 後，其他會話嘗試發送訊息時應該被拒絕。
- AC-148-05：設置適當的 `dialogExpiry` 值後，未在指定時間內答覆的訊息應該自動過期。
- AC-148-06：在 `/config` 介面中應該能看到並修改「Dialog expiry」和「Messages from your other sessions」設置。
- AC-148-07：設置 `notify_when_idle: true` 後，當會話進入閒置狀態時應該接收到相應的通知。
- AC-148-08：即使關閉了 Bedrock／Vertex／Foundry 和 telemetry，同機的會話之間仍應該能夠傳送訊息。
- AC-148-09：在 fullscreen 模式下，點擊長訊息應該能夠展開顯示完整內容。
- AC-148-10：當嘗試發送訊息到被標記為 held 且未設置「Always deliver」的會話時，應該看到適當的 held-drop 警告。
- AC-148-11：當訊息設置為「Always deliver」時，即使接收者暫時不可用，訊息也應該被保存並最終傳遞。
- AC-148-12：當訊息在指定時間內未被答覆時，應該觸發逾時未答覆通知。

# 開放問題（待確認，不自行決定）
- 實際的訊息傳遞機制是什麼（基於檔案系統、網路 sockets，還是其他方式）？
- 如何處理會話識別和身份驗證以確保訊息只傳送給預期的接收者？
- 訊息大小是否應該有限制，如果有的話限制是多少？
- 是否應該提供訊息歷史或日誌功能？
- 應該如何處理會話名稱衝突或重複的會話識別符？

# 依賴
- 無明確依賴（但可能需要基礎的會話管理功能）

# 建議里程碑
M3 — 範圍涉及跨會話通訊基礎設施，實際排程由PM依backlog決定。

# 變更紀錄
- 2026-12-06：初始版本，根據Claude Code changelog撰寫。