# REFAC-006：拆分 `loop_.rs`（純搬移）

## 2026-12-24 swe-20262364

**切法**：`loop_.rs` 1,097 行 → 269 行，只留 `mod`／`use`、`AgenticLoop` 結構與建構、`run`。其餘依行號搬到 `loop_/` 下 6 個新檔。

| 檔案 | 內容 |
|---|---|
| `loop_guard.rs` | `LoopGuard`、`no_progress_limit`、`parse_u32_env`、`truncate_str` |
| `events.rs` | `tool_result_message`、`emit*`、`push_tool_result`、`record_*` |
| `tool_permission.rs` | `ToolPermission`、`permission_gate`、`gate_target`、`refuse`、`is_readonly_tool`、`should_show_permission_notification` |
| `tool_call.rs` | `process_tool_call`、`classifier_failed_denied` |
| `generate.rs` | `tool_definitions`、`format_messages_for_openai`、`generate_with_fallback`、`TurnFallback`、`format_fallback_notice`、`retry_scope`、`primary_model_name` |
| `streaming.rs` | `run_streaming` |

**與交接單建議的差異**：只補上建議表沒列到的 `tool_definitions`，放在 `generate.rs`（它組的是模型請求的內容）。

**教訓**：
- 子模組可以直接用上層模組的私有欄位，所以 `AgenticLoop` 的欄位不必改可見度；但搬進子模組的 `LoopGuard` 有 3 個欄位被同層的 `max_turns.rs` 使用，要加 `pub(super)`。
- 中間步驟全部編得過，不代表最後一步也會過：檔頭的 `use` 在最後才收掉，測試以 `use super::*` 取得的 `Value` 這時才缺。只剩測試使用的匯入改為 `#[cfg(test)] use`。
- 模組依相依順序搬（被依賴的先搬），新檔的 `use` 可以一次寫成最終形式，不必每步改。
