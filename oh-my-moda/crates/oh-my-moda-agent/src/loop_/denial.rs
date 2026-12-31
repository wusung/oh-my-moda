//! 權限拒絕的上報與來源分類（REQ-171）。
//!
//! `report_denial` 將拒絕記入 `session_rules.denials` 並透過 `event_sink`
//! 送出 `permission_denied` 事件；兩件事互不依賴。
//! `denial_source` 決定 `decision_reason_type`。

use super::pre_tool_hook::HookGate;
use super::{AgenticLoop, ToolPermission};
use crate::denials::Source;
use oh_my_moda_config::settings::{PermissionPrompts, PermissionsSettings};
use oh_my_moda_model::traits::ToolCall;
use serde_json::json;
use std::io::IsTerminal;
use uuid::Uuid;

impl AgenticLoop {
    /// 記錄一次拒絕：先進入累積器，再送事件。兩件事互不依賴。
    /// `event_sink` 是 `None` 時不組事件，但累積器仍會寫入（AC-171-10）。
    pub(super) fn report_denial(&mut self, source: Source, call: &ToolCall, message: &str) {
        // 參數不是有效 JSON 是模型的錯誤，不是權限拒絕（FR-323-20）。
        if crate::tool::invalid_args::error(&call.name, &call.args).is_some() {
            return;
        }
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

    /// 這次判定若以拒絕收場，來源是什麼。`local`：由本機核准者決定。
    pub(super) fn denial_source(&self, permission: &ToolPermission, hook: &HookGate, local: bool) -> Source {
        classify(permission, hook, &self.settings.permissions, local, std::io::stdin().is_terminal())
    }
}

fn classify(permission: &ToolPermission, hook: &HookGate, perms: &PermissionsSettings, local: bool, tty: bool) -> Source {
    // 與 `answer_always_ask_with` 的判斷順序一致。
    let answerable = perms.prompts != PermissionPrompts::Deny && if perms.headless { perms.prompt_tool.is_some() } else { tty };
    match permission {
        ToolPermission::Deny(msg) if hook.is_hook_reason(msg) => Source::Hook,
        ToolPermission::Deny(_) => Source::Gate,
        _ if local => Source::User,
        ToolPermission::NeedsPrompt(..) if perms.deny_instead_of_prompting => Source::Gate, // 只在有 hook 時出現
        ToolPermission::ClassifierFailed(_) if tty => Source::User, // 這種詢問不看 `prompts`
        ToolPermission::ClassifierFailed(_) => Source::Default,
        _ if answerable => Source::User,
        ToolPermission::HookAsk(_) => Source::Hook,
        _ => Source::Default,
    }
}

#[cfg(test)]
mod tests;
