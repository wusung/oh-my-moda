# 功能說明
Claude Code 2.1.319 起支援終端機中的 MCP tasks：當 MCP 伺服器把某次工具呼叫當作 task（背景任務）執行時，Claude Code 會立即把該呼叫移到背景，並在 task 完成時把結果告知 Claude。並提供環境變數 `CLAUDE_CODE_DISABLE_MCP_TASK_BACKGROUND`，可讓 Claude Code 改為在工具呼叫內同步等待該 MCP task，而不移到背景。本 REQ 規範 ommd 的對應行為。

# Claude Code 行為（來源）
Claude Code 2.1.319（2026-11-06）changelog，Added 節，逐字原文：

> Added support for MCP tasks in the terminal: when an MCP server runs a tool call as a task, Claude Code moves it to the background right away and tells Claude the result when it finishes

> Added the `CLAUDE_CODE_DISABLE_MCP_TASK_BACKGROUND` environment variable to make Claude Code wait for an MCP task inside its tool call instead of moving it to the background right away

【來源: https://code.claude.com/docs/en/changelog（2.1.319, 2026-11-06）】

補充脈絡（不改寫來源語意）：
- 來源未說明：task 的偵測機制（伺服器宣告的 capability、回應中的 task 描述子）、即時回傳給模型的中間結果內容、完成結果的投遞管道（同回合注入？下一回合？SDK 事件？）、輪詢/推送模型、取消語意、以及與 `/tasks` 的整合方式；這些列為開放問題，不自行發明。
- 「moves it to the background right away」＝一旦判定該次工具呼叫是 server-run task，即不阻塞本次工具呼叫，改由背景追蹤至完成。
- 環境變數設為啟用時，行為退回「在工具呼叫內等待 task 完成」的同步語意。

# 使用者故事
作為使用 MCP 伺服器的 ommd 使用者，當 MCP 伺服器把耗時操作（例如長時間建置、資料遷移、遠端分析）以 task 形式執行時，我希望工具呼叫立刻返回、回合繼續推進，並在 task 完成時得知結果，而不是該次工具呼叫卡住整個回合；需要同步語意時（例如嚴格順序依賴），我希望能以環境變數切回同步等待。

# 功能需求 (FR)
- FR-130-01：當 MCP 伺服器對某次工具呼叫以 task 形式執行時（判定方式依 MCP 協定對應機制，見開放問題），ommd 必須立即將該呼叫轉為背景執行：工具呼叫不阻塞當前回合，模型繼續推進。
- FR-130-02：背景 task 完成時，ommd 必須把結果告知模型（投遞管道見開放問題），使模型能在後續推理中使用該結果；不得靜默遺失。
- FR-130-03：設定環境變數 `CLAUDE_CODE_DISABLE_MCP_TASK_BACKGROUND=1` 時，ommd 必須在該工具呼叫內同步等待 MCP task 完成，並以一般工具結果返回（行為等同 2.1.319 之前的同步語意）。
- FR-130-04：未設定該環境變數時，FR-130-01 的背景化為預設行為。
- FR-130-05：背景 task 的狀態必須可被使用者觀測（至少：可在工作階段中辨識有 task 在跑、其完成與否）；與 `/tasks` 的整合方式列為開放問題（見 REQ-112）。
- FR-130-06：task 失敗、被取消或伺服器中途斷線時，必須以明確結果告知模型與使用者，不得無限期掛起。
- FR-130-07：背景化不得改變工具呼叫的權限判定——權限檢查在背景化之前照常執行；不因背景化而繞過任何 deny 規則或提示。

# 非功能需求
- NFR-130-01：背景化決策（是否為 task）必須在工具呼叫路徑上快速完成，不得顯著增加一般（非 task）工具呼叫的延遲。
- NFR-130-02：任一 MCP 伺服器的 task 行為不得影響其他伺服器的工具呼叫。
- NFR-130-03：背景 task 的生命週期必須被追蹤；工作階段結束時未完成的 task 必須有明確的結束或分離語意（見開放問題），不得留下無法回收的殭屍狀態。

# 驗收條件（可測試）
- AC-130-01：以 fixture MCP 伺服器將某工具宣告/回傳為 task 執行（例如 3 秒後完成）；以 `-p` 執行觸發該工具的任務：工具呼叫立即返回（不等 3 秒），回合繼續；task 完成後，模型在後續輸出中可引用該結果。
- AC-130-02：設定 `CLAUDE_CODE_DISABLE_MCP_TASK_BACKGROUND=1` 後重跑相同 fixture：工具呼叫阻塞約 3 秒並同步回傳結果。
- AC-130-03：fixture task 執行中途使伺服器斷線：回合以明確的失敗結果繼續（不無限等待）。
- AC-130-04：fixture task 觸發權限提示（gated tool）：背景化不繞過權限檢查，提示行為與非 task 呼叫一致。
- AC-130-05：普通（非 task）MCP 工具呼叫不受本功能影響，行為與導入前一致。
- AC-130-06：未設定環境變數時為預設背景化；設定 `0`／空值的行為對齊上游實作（列為開放問題，測試先鎖定「未設定＝背景化」）。

# 開放問題（待確認，不自行決定）
- MCP 協定層面 task 的偵測與生命週期管理（capability negotiation、tasks/create／tasks/get 或其他具體方法名稱）以哪一版 MCP spec 為準？ommd 現有 MCP 客戶端是否已具備對應支援？
- task 完成結果的投遞管道：作為合成的工具結果訊息？系統提醒？SDK 事件？對 `-p` 與互動模式各是什麼？
- 背景化後工具呼叫立即回傳給模型的中間內容是什麼（佔位訊息？task id？）？
- 背景 task 與 `/tasks`（REQ-112）的關係：是否列為可停止的項目？
- 工作階段結束時未完成的背景 task：分離（detach）、取消，還是等待？
- 環境變數的其他合法值與非 `1` 值的語意；是否也接受 `true`？
- 逾時：背景 task 是否有預設逾時？是否可設定？
- 與 `CLAUDE_CODE_DISABLE_MCP_TASK_BACKGROUND` 之外的 task 相關設定（若上游有）的關係。

# 相依
- REQ-005-mcp.md（MCP 客戶端與 `--mcp-config`）
- REQ-112-session-tasks.md（`/tasks` 背景項目列表，可能的管理介面）
- REQ-128-deny-instead-of-prompting.md（背景化不得改變權限判定路徑）
- REQ-012-non-interactive.md（`-p` 路徑下的結果投遞）

# 建議里程碑
M2 — 依賴 MCP 客戶端成熟度（REQ-005）；建議在 MCP task 的 spec 細節確認後再排程實作。

# CC 2.1.358 實測（SA-139；sa 2027-01-01，`docs/architecture/SA-139/`）

stdio fixture、協定 2026-07-28、bwrap 斷網。

**何時宣告** `extensions["io.modelcontextprotocol/tasks"]`（每個請求的 `_meta`）：互動 TUI；`-p --input-format stream-json` 且 `CLAUDE_AUTO_BACKGROUND_TASKS=1`。一般 `-p`（含該變數）與 `CLAUDE_CODE_DISABLE_MCP_TASKS=1` 不宣告。未宣告時伺服器仍回 `resultType:"task"` → 工具錯誤「Unsupported result type 'task' for tools/call」，不輪詢。

| 情境 | 結果 |
|---|---|
| 收到 task | 立即回模型：「MCP tool "srv/job" started server-side task TASK1. It was moved to the background as task <id> and keeps running on the server; you'll receive a notification with the result when it completes, and you can keep working in the meantime. To stop it, use TaskStop with task_id "<id>"; the result arrives as a task notification.」 |
| 輪詢 | `tasks/get`，依 `pollIntervalMs`；頁尾「1 MCP task」 |
| 完成／失敗／取消 | task-notification，`status` `completed`／`failed`／`cancelled`；`result` 分別為工具文字、「Task failed: <message>」、「Task cancelled: Task was cancelled by the server」 |
| `/tasks` | 顯示 Status（含 `statusMessage`）、Runtime、checks every、Task、Server task；`x` 停止 → 送 `tasks/cancel` |
| `input_required` | 開 elicitation 對話框（「esc to answer later」）；接受 → `tasks/update` `{"k1":{"action":"accept","content":{}}}`，繼續輪詢 |
| `DISABLE_MCP_TASK_BACKGROUND=1` | 前景等待（顯示 statusMessage），`Esc` → `tasks/cancel`、顯示 Interrupted |
| 執行中 `/exit` | 確認框「Background work is running」：Exit and stop tasks／Move to background and exit／Stay |
| stream-json | `system` 事件 `task_started`（`task_type:"mcp_task"`）、`task_progress`、`task_updated`、`task_notification`、`background_tasks_changed` |
| 輪詢中 stdio 伺服器結束 | 15 秒內無通知，仍顯示 1 MCP task（之後行為未測） |

- 與條文不一致時以本表為準；REQ 漏列 `CLAUDE_CODE_DISABLE_MCP_TASKS`，本節補上。
- 未測：HTTP 傳輸、`-p` 等待背景 task 的上限、resume 後接續輪詢、子代理呼叫、`Exit and stop tasks` 是否送 `tasks/cancel`。

