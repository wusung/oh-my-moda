# 功能說明
雲端排程任務 (/schedule)：官方文件 routines：`/schedule` 對話式建立（別名 /routines）、Schedule/API/GitHub 三觸發器、cron ≥ 1h、one-off 自動關閉、`/schedule list|update|run`、每小時 100 次執上限、Enterprise 需 Remote sessions 開關。

# Claude Code 行為（來源）
基於官方文件 routines（2026-12 擷取，原文摘錄）：
- `/schedule`：對話式建立排程任務（別名 /routines）
- Schedule/API/GitHub 三觸發器
- cron ≥ 1h（一小時或以上的間隔）
- one-off 自動關閉（一次性任務執行後自動移除）
- `/schedule list|update|run`：列出、更新或執行排程任務
- 每小時 100 次執上限
- Enterprise 需 Remote sessions 開關

# 使用者故事
作為開發者，我想要透過 `/schedule` 指令來建立、管理和執行雲端排程任務，以便自動化重複性工作流程，例如定期檢查更新、自動備份或定期執行維護任務。

# 功能需求 (FR)
- FR-106-01：系統必須實作 `/schedule` 指令，進入對話模式以建立新的排程任務。
- FR-106-02：系統必須支援 Schedule/API/GitHub 三種觸發器類型。
- FR-106-03：系統必須支援 cron 表達式，其中間隔必須為一小時或以上。
- FR-106-04：one-off（一次性）排程任務在執行完成後必須自動關閉和移除。
- FR-106-05：系統必須實作 `/schedule list`、`/schedule update` 和 `/schedule run` 子命令。
- FR-106-06：單個工作區內的排程任務執行次數必須限制為每小時不超過 100 次。
- FR-106-07：Enterprise 版本必須要求 Remote sessions 功能已啟用才能使用排程任務。

# 非功能需求 (NFR)
- NFR-106-01：排程任務的建立和修改必須在合理時間內完成。
- NFR-106-02：當指定的觸發器參數無效時，系統必須提供明確的錯誤訊息。
- NFR-106-03：排程任務的執行必須有適當的錯誤處理和失敗通知機制。

# 驗收條件（可測試）
- AC-106-01：執行 `claude schedule` 時，系統應進入對話模式以建立新的排程任務。
- AC-106-02：執行 `claude schedule list` 時，系統應列出所有已定義的排程任務。
- AC-106-03：執行 `claude schedule run <task-id>` 時，系統應執行指定的排程任務。
- AC-106-04：執行一次性排程任務後，該任務應自動從列表中移除。
- AC-106-05：單個工作區內的排程任務在任何一小時內的執行次數不應超過 100 次。

# 相依
- REQ-106-schedule-cloud-tasks.md（自我參考，說明此功能本身）
- REQ-047-remote-control（遠端控制，Enterprise 版功能依賴）
- REQ-066-mcp-subcommand（MCP 伺服器管理，可能的觸發器類型）

# 建議里程碑
M3 - 這是一個進階功能，建議在核心功能穩定後實作

# 開放問題
- 是否應該支援更精細的時間間隔（如分鐘級別）用於非 Enterprise 版本？
- 是否應該提供排程任務的導入/導出功能（以 JSON 或 YAML 格式）？
- 是否應該支援任務依賴性（一個任務的完成觸發另一個任務）？
- 是否應該支援視圖介面來管理排程任務而非僅限命令列？