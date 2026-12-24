//! 事件輸出（SA-012）與 session 歷史紀錄（REQ-010）。

use super::{mcp_alias, AgenticLoop};
use oh_my_moda_model::thinking;
use oh_my_moda_model::traits::Generation;
use serde_json::json;

/// Build a tool-result `Generation`. When `is_error` is set, the message uses the
/// `\x00TOOL_CALL_ERROR:` sentinel so wire serialization marks it `is_error`.
pub(super) fn tool_result_message(tool_call_id: &str, content: String, is_error: bool) -> Generation {
    let prefix = if is_error { "\x00TOOL_CALL_ERROR:" } else { "\x00TOOL_CALL_ID:" };
    Generation {
        thinking: Vec::new(), usage: None,
        text: format!("{}{}\n{}", prefix, tool_call_id, content),
        tool_calls: Vec::new(),
    }
}

impl AgenticLoop {
    /// Emit a raw event to the registered sink, if any (SA-012).
    fn emit(&mut self, event: serde_json::Value) {
        if let Some(sink) = self.event_sink.as_mut() {
            sink(event);
        }
    }
    /// Emit an `assistant` event carrying the given generation (SA-012).
    pub(super) fn emit_assistant_event(&mut self, generation: &Generation) {
        if self.event_sink.is_none() {
            return;
        }
        let mut content = thinking::to_content(&generation.thinking);
        if !generation.text.is_empty() {
            content.push(json!({"type": "text", "text": generation.text}));
        }
        for tc in &generation.tool_calls {
            content.push(json!({
                "type": "tool_use",
                "id": tc.id,
                "name": tc.name,
                "input": tc.args,
            }));
        }
        let stop_reason = if generation.tool_calls.is_empty() { "end_turn" } else { "tool_use" };
        let mut message = json!({
            "role": "assistant",
            "model": self.event_model.clone().unwrap_or_default(),
            "content": content,
            "stop_reason": stop_reason,
        });
        if let Some(u) = &generation.usage {
            message["usage"] = json!({
                "input_tokens": u.input_tokens,
                "output_tokens": u.output_tokens,
            });
        }
        if let Some(ref pid) = self.parent_tool_use_id {
            message["parent_tool_use_id"] = json!(pid);
        }
        let session_id = self.session_id.clone();
        self.emit(json!({
            "type": "assistant",
            "message": message,
            "session_id": session_id,
        }));
    }
    /// Emit a `user` event carrying a `tool_result` block (SA-012).
    fn emit_tool_result_event(&mut self, tool_call_id: &str, content: &str, is_error: bool) {
        if self.event_sink.is_none() {
            return;
        }
        let session_id = self.session_id.clone();
        self.emit(json!({
            "type": "user",
            "message": {
                "role": "user",
                "content": [{
                    "type": "tool_result",
                    "tool_use_id": tool_call_id,
                    "content": content,
                    "is_error": is_error,
                }]
            },
            "session_id": session_id,
        }));
    }
    /// Record a tool result in history and emit the corresponding `user` event.
    pub(super) fn push_tool_result(&mut self, messages: &mut Vec<Generation>, tool_call_id: &str, content: String, is_error: bool) {
        messages.push(tool_result_message(tool_call_id, content.clone(), is_error));
        self.record_tool_result(tool_call_id, &content, is_error);
        self.emit_tool_result_event(tool_call_id, &content, is_error);
    }
    pub(super) fn record_assistant_tool_calls(&mut self, messages: &mut Vec<Generation>, generation: &Generation) {
        self.record_assistant(&mcp_alias::rename_mcp_history_calls(messages, generation));
    }
    /// Append an entry to the session history file (if recording is enabled).
    pub(super) fn record_history(&self, entry: crate::history::HistoryEntry) {
        if let Some(rec) = &self.history_recorder {
            rec.record(entry);
        }
    }
    /// Record an assistant message (with or without tool calls).
    pub(super) fn record_assistant(&self, generation: &Generation) {
        if let Some(rec) = &self.history_recorder {
            rec.record_assistant(generation); // D-048：附 stop_reason／usage
        }
    }
    /// Record a tool result message (keeps tool_use/tool_result pairs intact).
    pub(super) fn record_tool_result(&self, tool_call_id: &str, content: &str, is_error: bool) {
        self.record_history(crate::history::HistoryEntry::ToolResult {
            tool_call_id: tool_call_id.to_string(),
            content: content.to_string(),
            is_error,
        });
    }
}
