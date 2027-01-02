# oh my moda 使用指南（本 worktree 的 MCP schema 相容章節）

> 本檔的正本維護於 repo 根目錄的 `docs/usage.md`；此處僅補充 SA-417 的「MCP 工具 input schema 相容」章節，標示 `v0.12.0 起，尚未出版`，隨本 PR 一併提交。

## MCP 工具 input schema 相容（SA-417；v0.12.0 起，尚未出版）

MCP 伺服器回傳的 `tools/list` 工具定義中，`inputSchema` 若根層是 `allOf`/`anyOf`/`oneOf`、或根不是 `type: object`，Anthropic API 會以 400 拒絕整個模型請求。ommd 從 v0.12.0 起會在送模型前先對 `inputSchema` 做相容處理，讓不合規的單一工具不拖垮同伺服器的其他工具，也不讓整個請求失敗。

### 攤平（FR-287-12）

根為 `type: object` 且含 `allOf`/`anyOf`/`oneOf` 時，ommd 會將各分支的 `properties` 合併到根層，並加上 `additionalProperties: true`、移除組合字：

- `allOf`：`properties` 與 `required` 取聯集；description 前加 `Input constraint: all listed parameters apply together (flattened from a JSON Schema allOf).`
- `anyOf`：`properties` 合併；`required` 取「根 ∪ 各分支交集」（D1）；description 前加 `Input constraint: Provide parameters for at least one of: (a) or (b).`
- `oneOf`：`properties` 合併；`required` 同 `anyOf`；description 前加 `Input constraint: Provide exactly one of: (a) or (b).`

同名但型別不同的屬性會變成 `{"anyOf": [<型別1>, <型別2>]}`。本地 `$ref`（`#/...`）會被遞解並保留 `$defs`；`$ref` 遞解深度上限 8，超過則視為不合規。內層的 `anyOf`（在 `properties` 裡）不動。

### 排除（FR-287-13）

下列情況的工具不送給模型，同伺服器其他工具照常：

- 根不是 JSON 物件
- 根 `type` 不是 `object`
- 未宣告 `$schema` 或宣告 2020-12 但不符 JSON Schema 2020-12 meta-schema（宣告 draft-07 者不檢查 meta-schema，照送）
- 頂層屬性名不符 `^[a-zA-Z0-9_.-]{1,64}$`
- 攤平後仍不合規

### 告知（FR-287-14）

每個被排除的工具在 stderr 輸出一行（格式：`ommd: MCP server 's': tool 't' not registered: <原因>`），並以系統訊息段 `# Unavailable MCP Tools` 告訴模型被排除的工具名稱、伺服器與原因。工具名稱與原因是第三方資料，進入模型內容或終端機前會去掉控制字元、跳脫 `<`、加引號並限制長度（各欄最多 200 字元）。`--bare` 只印 stderr，不送模型。

### 重新載入（FR-287-15）

收到 `notifications/tools/list_changed` 或伺服器重連後會重新判定 schema；修好的工具會回到清單，排除段隨之消失。

### 範例

假設伺服器 `s` 提供工具 `echo`，其 `inputSchema` 為：

```json
{
  "type": "object",
  "anyOf": [
    {"properties": {"text": {"type": "string"}}, "required": ["text"]},
    {"properties": {"count": {"type": "integer"}}}
  ]
}
```

ommd 會攤平成：

```json
{
  "type": "object",
  "properties": {"text": {"type": "string"}, "count": {"type": "integer"}},
  "required": [],
  "additionalProperties": true,
  "description": "Input constraint: Provide parameters for at least one of: (a) or (b)."
}
```

若 `inputSchema` 是 `{"type": "string"}`（根非 object），則 `echo` 不送給模型，stderr 印一行排除訊息，模型看到的 `# Unavailable MCP Tools` 會列出 `s` 的 `echo` 與原因。

### 對照：子代理（D2）

子代理繼承父代理的 MCP 工具（壞工具仍被過濾），但不收到 `# Unavailable MCP Tools` 排除段；`--permission-prompt-tool` 即使指向被排除的工具，仍可呼叫（走原始清單，D4）。
