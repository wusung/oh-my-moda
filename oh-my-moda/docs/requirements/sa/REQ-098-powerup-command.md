# 功能說明
`/powerup` 開啟互動式學習課程（Powerup），引導使用者透過逐步練習學習 Claude Code 的功能；每個課程為一個互動任務，完成後解鎖新功能或概念。

# Claude Code 行為（來源）
基於官方文件 commands（2026-12 擷取，原文摘錄）：
- `/powerup`：Start an interactive lesson to learn Claude Code features. Each lesson is an interactive task that teaches a specific concept or feature.{: .doc}
- 可在回應進行中佇列執行（與其他指令相同的 queue 語義：Claude 回應完畢後執行）。{: .doc}

# 使用者故事
作為新手使用者，我想透過互動式教學學習 Claude Code 的各項功能，而不需要閱讀冗長的文件或外部教學影片；作為有經驗的使用者，我想快速熟悉新功能或較少使用的指令。

# 功能需求 (FR)
- FR-098-01：系統必須實作 `/powerup`：開啟互動式學習課程介面，顯示可用課程列表。
- FR-098-02：使用者可選擇課程進行互動學習；課程內容應包含說明、範例與練習任務。
- FR-098-03：完成課程後，系統應記錄使用者已學習該功能，並在適當時候提供相關提示或建議。
- FR-098-04：`/powerup` 必須在 Claude 回應進行中立即執行（不排隊至回合結束）。
- FR-098-05：課程應涵蓋基礎指令（如 `/copy`、`/rename`、 `/status`）、進階功能（如 Artifacts、MCP）與工作流程（如 `/loop`、`/goal`）。

# 非功能需求 (NFR)
- NFR-098-01：互動課程不得中斷進行中的回合；關閉後 UI 完全恢復。
- NFR-098-02：課程進度應持久化儲存，使用者可繼續未完成的課程。
- NFR-098-03：課程內容應適合不同經驗程度的使用者，提供跳過已知內容的選項。

# 驗收條件（可測試）
- AC-098-01：`/powerup` → 顯示互動課程選單，列出可用課程名稱與簡短描述。
- AC-098-02：選擇課程後 → 顯示課程說明、範例代碼與互動練習任務。
- AC-098-03：完成課程練習 → 系統標記該課程為已完成，並返回主選單。
- AC-098-04：Claude 回應進行中輸入 `/powerup` → 於回合結束後執行，開啟課程選單。

# 相依
- REQ-003-slash-commands（指令解析）
- REQ-086-effort-level（可能用於課程難度評估）
- REQ-095-copy-command、REQ-096-rename-command、REQ-097-status-command（基礎指令課程可能相依）
- REQ-093-artifacts、REQ-066-mcp-subcommand（進階功能課程可能相依）

# 建議里程碑
M3 — 互動學習功能，與其他小型 UX 指令同批。

# 開放問題
- 課程內容的來源與更新機制（是否需連線下載最新課程？）需導入決策。
- 是否應允許社區貢獻課程內容？需導入決策。
- 課程追蹤與進度儲存的具體機制（使用何種儲存方式？）需設計。