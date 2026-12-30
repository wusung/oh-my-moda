//! `UserPromptSubmit` hook 的輸入與回合內容（SA-346；REQ-309）。

use super::AgenticLoop;
use super::stop_hook;
use crate::agent::Agent;
use crate::history::HistoryEntry;
use crate::system_reminder;
use super::user_messages::MidTurnInbox;
use oh_my_moda_hooks::{Hooks, PromptContext, UserPromptInput, UserPromptOutcome};
use oh_my_moda_model::traits::Generation;
use serde_json::Value;
use std::path::PathBuf;
use std::sync::Mutex;

/// 一則使用者訊息與它的 hook 內容。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UserMessage { pub text: String, pub contexts: Vec<PromptContext> }

/// 下一個回合要附上的內容，以及回合中送來的一般訊息來源。
#[derive(Default)]
pub struct PromptInputs {
    pub inbox: Option<MidTurnInbox>,
    pub(crate) contexts: Mutex<Vec<PromptContext>>,
}

/// 執行 `UserPromptSubmit` hook 所需的全部資料；取得後不需要 agent 的鎖。
pub struct PromptHooks {
    hooks: Hooks,
    session_id: String,
    cwd: String,
    permission_mode: String,
    scratchpad_dir: Option<PathBuf>,
    transcript_path: Option<PathBuf>,
    session_title: Option<String>,
    plan_mode: bool,
}

impl Agent {
    /// 沒有設定這個 hook 時為 `None`。會話代號由呼叫方依序取
    /// `self.event_session_id`、`self.session_id`、參數傳入，與其他 hook 相同。
    pub fn prompt_hooks(&self, session_id: String, session_title: Option<String>) -> Option<PromptHooks> {
        let hooks = Hooks::new(self.settings.as_ref().clone()).with_plugins(self.plugin_hooks());
        if !hooks.has_user_prompt() {
            return None;
        }
        let cwd = crate::exec_cwd::current().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
        let permission_mode = format!("{:?}", self.settings.permissions.mode).to_ascii_lowercase();
        let scratchpad_dir = self.scratchpad_dir.clone();
        Some(PromptHooks {
            hooks,
            session_id,
            cwd,
            permission_mode,
            scratchpad_dir,
            transcript_path: None,
            session_title,
            plan_mode: false,
        })
    }

    /// 把下一個回合要附上的 hook 內容暫存起來，供該回合使用。
    pub fn hold_prompt_contexts(&self, contexts: Vec<PromptContext>) {
        self.prompt_inputs.contexts.lock().unwrap().extend(contexts);
    }

    /// 回合之外送出一個 stream-json 事件；沒有 `event_sink` 時不做任何事。
    pub fn emit_event(&self, event: Value) {
        if let Some(sink) = self.event_sink.lock().unwrap().as_mut() {
            sink(event);
        }
    }
}

impl PromptHooks {
    /// 執行 `UserPromptSubmit` hook，回傳判定結果。
    pub async fn check(&self, prompt: &str) -> UserPromptOutcome {
        let input = UserPromptInput {
            session_id: &self.session_id,
            cwd: &self.cwd,
            permission_mode: &self.permission_mode,
            scratchpad_dir: self.scratchpad_dir.as_deref(),
            transcript_path: self.transcript_path.as_deref(),
            session_title: self.session_title.as_deref(),
            prompt,
        };
        self.hooks.run_user_prompt(input).await
    }
}

impl AgenticLoop {
    /// 把暫存的 `UserPromptSubmit` hook 內容以 `HistoryEntry::Injected` 寫入 `messages`。
    pub(super) fn push_prompt_contexts(&self, messages: &mut Vec<Generation>, contexts: Vec<PromptContext>) {
        for ctx in contexts {
            let shown = stop_hook::shorten(&ctx.text);
            let prefix = if ctx.plain { "UserPromptSubmit hook success: " } else { "UserPromptSubmit hook additional context: " };
            let text = system_reminder::wrap(&format!("{prefix}{shown}"));
            let entry = HistoryEntry::Injected { text };
            messages.push(entry.to_generation());
            self.record_history(entry);
        }
    }
}
