//! 權限拒絕的上報與來源分類（REQ-171）。
//!
//! `report_denial` 將拒絕記入 `session_rules.denials` 並透過 `event_sink`
//! 送出 `permission_denied` 事件；兩件事互不依賴。
//! `answer_source` 從權限判定與本機核准狀態推斷 `decision_reason_type` 的來源分類。

use super::{AgenticLoop, ToolPermission};
use crate::denials::Source;
use oh_my_moda_model::traits::ToolCall;
use serde_json::json;
use std::io::IsTerminal;
use uuid::Uuid;

impl AgenticLoop {
    /// 記錄一次拒絕：先進入累積器，再送事件。兩件事互不依賴。
    /// `event_sink` 是 `None` 時不組事件，但累積器仍會寫入（AC-171-10）。
    pub(super) fn report_denial(&mut self, source: Source, call: &ToolCall, message: &str) {
        self.session_rules.denials.add(source, call);
        let Some(sink) = self.event_sink.as_mut() else { return };
        sink(json!({
            "type": "system",
            "subtype": "permission_denied",
            "tool_name": call.name,
            "tool_use_id": call.id,
            "decision_reason_type": source.as_str(),
            "message": message,
            "uuid": Uuid::new_v4(),
            "session_id": self.session_id,
        }));
    }

    /// 從權限判定與本機核准狀態推斷拒絕來源。
    /// 有本機核准者或有人能回答 → `User`；否則 `HookAsk` → `Hook`，其他 → `Default`。
    pub(super) fn answer_source(&self, permission: &ToolPermission, local: bool) -> Source {
        if local {
            return Source::User;
        }
        let answerable = super::prompt_answer::decide_interactive(&self.settings, std::io::stdin().is_terminal());
        if answerable {
            return Source::User;
        }
        match permission {
            ToolPermission::HookAsk(_) => Source::Hook,
            _ => Source::Default,
        }
    }
}

#[cfg(test)]
mod tests;
