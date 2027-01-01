# 功能說明
`--forward-subagent-text` 選項將子代理的 text/thinking 領域作為 assistant/user 訊息轉發（包含 parent_tool_use_id），僅在 `--print` 和 `--output-format=stream-json` 下生效。

# Claude Code 行為（來源）
基於官方文件 commands（2026-12 擷取，原文摘錄）：
- `--forward-subagent-text`：Forward subagent text and thinking blocks as assistant/user messages with parent_tool_use_id set (only works with --print and --output-format=stream-json){: .doc}

# 使用者故事
作為除錯複�代理系統的開發者，我想查看子代理的內部思考過程和文字訊息，以便理解多代理協作的流程並除錯問題，而不需要修改代理代碼或依賴外部日誌系統。

# 功能需求 (FR)
- FR-039-01：系統必須實作 `--forward-subagent-text` 選項：將子代理的 text/thinking 訊息轉發為 assistant/user 訊息。
- FR-039-02：轉發的訊息必須包含 parent_tool_use_id 以維護訊息追溯性。
- FR-039-03：此選項僅在 `--print` 和 `--output-format=stream-json` 模式下生效。
- FR-039-04：轉發必須包括子代理的思考過程（thinking blocks）和文字回應（text blocks）。

# 非功能需求 (NFR)
- NFR-039-01：轉發的訊息不應增加顯著的處理開銷。
- NFR-039-02：轉發格式必須與標準訊息格式一致，以不破壞現有解析邏輯。

# 驗收條件（可測試）
- AC-039-01：在 `--print --output-format=stream-json` 模式下使用 `--forward-subagent-text` → 子代理的 text/thinking 訊息會以 assistant/user 訊息形式出現在輸出中。
- AC-039-02：轉發的訊息包含正確的 parent_tool_use_id。
- AC-039-03：在未使用 `--forward-subagent-text` 或未使用 `--print --output-format=stream-json` 時 → 子代理的訊息不會被轉發。

# 相依
- REQ-003-slash-commands（指令解析）
- REQ-030-hooks（hooks 系統，子代理可能依賴 hooks）

# 建議里程碑
M2 — 基礎功能增強，與其他選項旗標同批。

# 開放問題
- 是否應提供選項來控制轉發的訊息類型（僅 text、僅 thinking，或兩者）？需導入決策。
- 轉發訊息應該保留什麼樣的格式標記以區分不同來源的訊息？需設計。

## CC 2.1.358 實測：轉發子代理事件的 `message.model`（sa 2027-01-01，D-351，`docs/architecture/D-351/`）

`-p --output-format stream-json --forward-subagent-text`，stub 回應的 `model` 加前綴以分辨來源。`message.model`＝**API 回應的 `model` 字串**。

| 代理定義／設定 | 送出的請求 `model` | 事件回報 |
|---|---|---|
| `model: haiku` | `claude-haiku-5-5` | 回應值 |
| 加 `modelOverrides` | 覆寫值 | 回應值 |
| 完整 ID | 原值 | 回應值 |
| haiku 連續 529 後 `--fallback-model claude-sonnet-4-6` | 改送 fallback | fallback 那次的回應值 |

不帶 `--forward-subagent-text` 時沒有子代理的 `assistant` 事件。
