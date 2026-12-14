# 功能說明
`--include-partial-messages` 選項：在 `--output-format stream-json` 模式下，包含原始 SSE stream_event 事件在輸出中。此選項僅在搭配 `--output-format stream-json` 時有效。

# Claude Code 行為（來源）- 對照說明
- Claude Code 的 `--include-partial-messages` 選項會在使用 `--output-format stream-json` 時，將原始的 SSE stream_event 事件包含在輸出中，除一般的 assistant/user 訊息以外。這些事件包含工具呼叫的中間狀態、進度更新等內容，除非特別過濾。
- 來源：`claude --help` 說明：「Include raw SSE stream_event events in stream-json output (requires --output-format stream-json)」【來源: cli-reference】

# 使用者故事
作為除錯 ommd 內部運作的開發者，我希望能在 stream-json 模式下看到原始的 SSE 事件，以便除錯工具呼叫的中間狀態和進度訊息；作為開發除錯工具的開發者，我希望 ommd 能提供與 Claude Code 一致的 stream-event 輸出，以便相容現有的除錯和監控工具。

# 功能需求 (FR)
- FR-214-01: 當同時指定 `--output-format stream-json` 和 `--include-partial-messages` 時，ommd 必須在標準輸出中包含原始的 SSE stream_event 事件，格式為 JSON 行（JSONL），每行代表一個事件。
- FR-214-02: stream_event 事件必須包含與 Claude Code 相容的欄位，包括但不限於：`type`（事件類型）、`session_id`、`message`（工具呼叫結果或進度訊息）等。
- FR-214-03: 當未指定 `--include-partial-messages` 時（即使指定了 `--output-format stream-json`），ommd 不得輸出 stream_event 事件，僅輸出標準的 assistant/user/result 事件。
- FR-214-04: `--include-partial-messages` 選項必須只能搭配 `--output-format stream-json` 使用；如果搭配其他 `--output-format` 值（如 text 或 json），ommd 必須在啟動時顯示錯誤訊息並退出。
- FR-214-05: stream_event 事件的內容必須 faithful 地反映來自模型端點的原始 SSE 資料，不得進行額外的處理或過濾（除非是必要的 JSON 解析以確保有效性）。

# 非功能需求
- NFR-214-01: 包含 stream_event 事件不得顯著增加輸出延遲；事件必須即時傳輸，與不使用此選項時的延遲差異不得超過 10ms。
- NFR-214-02: stream_event 事件的大小不得被人為限制；ommd 必須傳輸收到的完整事件資料。
- NFR-214-03: 此選項不得影響 `--output-format text` 或 `--output-format json` 的正常運作；這些模式的行為必須保持不變。

# 驗收條件（可測試）
- AC-214-01: 執行 `ommd --output-format stream-json --include-partial-messages --print "測試訊息"` → 輸出必須包含至少一個 `type` 為 `stream_event` 的 JSON 行（經由 `jq 'select(.type == "stream_event")'` 可過濾出），且該行必須是有效的 JSON。
- AC-214-02: 執行 `ommd --output-format stream-json --print "測試訊息"`（未包含 `--include-partial-messages`） → 輸出不得包含任何 `type` 為 `stream_event` 的 JSON 行。
- AC-214-03: 執行 `ommd --output-format text --include-partial-messages --print "測試訊息"` → ommd 必須以非零退出代號結束，且 stderr 必須包含錯誤訊息，指出 `--include-partial-messages` 只能與 `--output-format stream-json` 搭配使用。
- AC-214-04: 執行 `ommd --output-format json --include-partial-messages --print "測試訊息"` → ommd 必須以非零退出代號結束，且 stderr 必須包含錯誤訊息，指出 `--include-partial-messages` 只能與 `--output-format stream-json` 搭配使用。
- AC-214-05: 使用工具呼叫會產生明顯進度的提示（例如需要讀取大檔案的工具），在 `--output-format stream-json --include-partial-messages` 模式下，必須能在 stream_event 事件中觀察到與該進度相關的訊息。

# 開放問題（待確認，不自行決定）
- stream_event 事件中應該包含哪些具體欄位？應該完全複製 Claude Code 的格式，還是可以簡化？
- 是否應該對 stream_event 事件進行任何最基本的驗證（如確保是有效 JSON），還是應該原樣傳輸收到的資料？
- 在什麼情況下應該過濾或省略某些 stream_event 事件（例如重複的心跳事件）？

# 相依
- REQ-031-io-format.md（定義了 `--output-format` 選項的基本行為）

# 建議里程碑
M1（此功能屬於除錯和內省能力的基礎）— 實際排程由 PM 依 backlog 決定。

# 變更紀錄
- 2026-12-06：初始版本創建