# 功能說明
`--forward-subagent-text` 旗標控制子代理（subagent）產生的文字與 thinking blocks 是否轉發到主代理的 stream-json 輸出中。啟用時，這些區塊會以 assistant/user 訊息形式出現，並帶有 `parent_tool_use_id` 指向觸發該子代理的 tool_use。僅在 `--print` 且 `--output-format=stream-json` 下有效。

# Claude Code 行為（來源）
基於 `claude --help` 實際輸出：
- `--forward-subagent-text`：Forward subagent text and thinking blocks as assistant/user messages with `parent_tool_use_id` set（僅在 `--print` 且 `--output-format=stream-json` 下有效）。{: .claude-help}

# 使用者故事
作為透過 SDK／管線程式化驅動 Claude Code 的開發者，我希望在串流輸出中看到子代理的思考與文字內容（而不僅是最終結果），以便即時監控多代理任務的進度並除錯。

# 功能需求 (FR)
- FR-071-01：系統必須實作 `--forward-subagent-text`：啟用時，subagent 的 text 與 thinking blocks 以 assistant/user 訊息形式出現在 stream-json 事件流中。
- FR-071-02：上述轉發的每則訊息必須帶有 `parent_tool_use_id` 欄位，值為觸發該 subagent 的 tool_use 區塊的 id；上層可據此重建「哪個工具呼叫產生了哪些子訊息」。
- FR-071-03：此旗標僅在同時指定 `--print` 與 `--output-format=stream-json` 時生效；在其他輸出格式（text、json）或無 `--print` 時，系統必須以非零退出並輸出明確錯誤（不得靜默忽略）。
- FR-071-04：未指定本旗標時（預設），stream-json 輸出不包含 subagent 內文訊息，維持既有行為與相容性。
- FR-071-05：無子代理呼叫的會話中啟用本旗標不得改變輸出（no-op），不得新增空訊息。

# 非功能需求 (NFR)
- NFR-071-01：轉發機制不得緩衝整個子代理對話後才輸出；必須隨產生隨串流，附加延遲應在同一次 flush 週期內。
- NFR-071-02：轉發的 thinking blocks 僅在使用者明確提供本旗標時出現；預設輸出不得外洩 thinking 內容。
- NFR-071-03：`parent_tool_use_id` 必須是合法的 tool_use id 格式，且與對應的 tool_use 區塊一一對應。

# 驗收條件（可測試）
- AC-071-01：以 `--print --output-format=stream-json --forward-subagent-text` 執行含子代理呼叫的任務，輸出流中可解析出至少一則帶 `parent_tool_use_id` 的 assistant 或 user 訊息，且其 `parent_tool_use_id` 能對應到流中某個 tool_use 區塊的 id。
- AC-071-02：相同任務不加本旗標時，輸出流中不存在帶 `parent_tool_use_id` 的 subagent 內文訊息。
- AC-071-03：`--forward-subagent-text` 搭配 `--output-format=json`（非 stream-json）執行，必須以非零退出並輸出說明此旗標僅支援 stream-json 的錯誤訊息。
- AC-071-04：`--forward-subagent-text` 搭配 `--output-format=stream-json` 但未給 `--print`，依 FR-071-03 以非零結束並輸出錯誤，且不得 panic。（PM 2027-01-01：原寫「錯誤或忽略」與 FR-071-03 不一致，以 FR 為準。）
- AC-071-05：無任何子代理呼叫的會話，啟用本旗標後的輸出事件序列與未啟用時一致。

# 相依
- REQ-031-io-format（--output-format=stream-json 的事件格式定義）。
- REQ-006-subagents（子代理機制與 parent/tool_use 關聯）。
- REQ-016-run / REQ-001（--print 非互動模式）。

# 建議里程碑
M2 — 依賴 stream-json 事件管線與子代理機制成熟後實作；優先級低於核心 agent loop。

# 開放問題
- 轉發的 thinking blocks 是否需要額外旗標單獨控制（text 轉發、thinking 不轉發）？目前依 `--help` 所述為同旗標轉發兩者。
- `parent_tool_use_id` 在多層巢狀子代理（subagent 再起 subagent）時是否逐層帶出完整鏈？
- 非 `--print` 的互動模式下是否有對應需求（本 REQ 明確不包含）？
