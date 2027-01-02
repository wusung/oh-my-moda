//! `UserPromptSubmit` hook 的執行資料，以及 hook 內容如何傳入回合（SA-346 第 2 批；REQ-309）。
//!
//! hook 由 CLI 在回合開始之前執行：到了迴圈內，技能已展開，原文也已寫進會話紀錄，來不及擋下。

use super::{stop_hook, user_messages::MidTurnInbox, AgenticLoop};
use crate::agent::Agent;
use crate::cli_session_store::SessionStore;
use crate::history::{HistoryEntry, HistoryRecorder};
use crate::plan_mode::PlanModeState;
use crate::system_reminder;
use oh_my_moda_hooks::{Hooks, PromptContext, UserPromptInput, UserPromptOutcome};
use oh_my_moda_model::traits::Generation;
use serde_json::Value;
use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};
use uuid::Uuid;

/// hook 的 `sessionTitle` 最多幾個字元。
const MAX_TITLE: usize = 300;

/// 一則使用者訊息與它的 hook 內容。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UserMessage {
    pub text: String,
    pub contexts: Vec<PromptContext>,
}

/// 使用者訊息進入回合的兩個來源。
#[derive(Default)]
pub struct PromptInputs {
    /// D-199：工具執行期間排入的使用者訊息，每個回合交給主迴圈；子代理不設。
    pub inbox: Option<MidTurnInbox>,
    /// 下一個回合要附上的 hook 內容。
    contexts: Mutex<Vec<PromptContext>>,
}

impl PromptInputs {
    /// 取走要附上的 hook 內容；每段只附上一次。
    pub(crate) fn take_contexts(&self) -> Vec<PromptContext> {
        std::mem::take(&mut *self.contexts.lock().unwrap_or_else(PoisonError::into_inner))
    }
}

/// 執行 `UserPromptSubmit` hook 所需的全部資料；取得後不需要 agent 的鎖。
pub struct PromptHooks {
    hooks: Hooks,
    session_id: String,
    scratchpad_dir: Option<PathBuf>,
    recorder: Option<HistoryRecorder>,
    /// 與 agent 共用，因此 `/plan` 切換後讀到的是目前的模式。
    plan_mode: PlanModeState,
}

impl Agent {
    /// 沒有設定這個 hook 時為 `None`。`session_id` 只在 agent 自己沒有會話代號時使用，與其他 hook 的值一致。
    pub fn prompt_hooks(&self, session_id: String) -> Option<PromptHooks> {
        let hooks = Hooks::new(self.settings.as_ref().clone())
            .with_plugins(self.plugin_hooks())
            .with_agent(self.agent_hooks()); // SA-392：代理定義的 hooks 與設定檔／外掛 hook 同一執行端
        hooks.has_user_prompt().then(|| PromptHooks {
            hooks,
            session_id: self.event_session_id.clone().or_else(|| self.session_id.map(|id| id.to_string())).unwrap_or(session_id),
            scratchpad_dir: self.scratchpad_dir.clone(),
            recorder: self.history_recorder.clone(),
            plan_mode: self.plan_mode.clone(),
        })
    }

    /// 暫存 hook 的內容，由下一個回合附在使用者訊息之後。
    pub fn hold_prompt_contexts(&self, contexts: Vec<PromptContext>) {
        self.prompt_inputs.contexts.lock().unwrap_or_else(PoisonError::into_inner).extend(contexts);
    }

    /// 回合之外送出一個 stream-json 事件；沒有 `event_sink` 時不做任何事。
    pub fn emit_event(&self, event: Value) {
        if let Some(sink) = self.event_sink.lock().unwrap_or_else(PoisonError::into_inner).as_mut() {
            sink(event);
        }
    }
}

impl PromptHooks {
    pub fn session_id(&self) -> &str {
        &self.session_id
    }

    /// 把會話命名為 `title`（去掉前後空白），回傳寫入的名稱；沒有存檔的會話不處理，回 `Ok(None)`。
    pub fn rename_session(&self, title: &str) -> Result<Option<String>, String> {
        let Some(id) = Uuid::parse_str(&self.session_id).ok() else { return Ok(None) };
        let store = SessionStore::with_default_dir();
        if store.read_existing(&id).map_err(|e| e.to_string())?.is_none() {
            return Ok(None);
        }
        let name = title.trim();
        if name.is_empty() {
            return Err("it is empty".to_string());
        }
        if name.chars().count() > MAX_TITLE {
            return Err(format!("it is longer than {MAX_TITLE} characters"));
        }
        store.set_name(&id, name).map_err(|e| e.to_string())?;
        Ok(Some(name.to_string()))
    }

    /// 對一則訊息執行全部 hook。從會話紀錄讀目前名稱放入 `session_title`。
    pub async fn check(&self, prompt: &str) -> UserPromptOutcome {
        let cwd = crate::exec_cwd::current().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
        let transcript = self.recorder.as_ref().and_then(HistoryRecorder::transcript_path);
        let mode = serde_json::to_value(self.plan_mode.get()).ok();
        let session_title = Uuid::parse_str(&self.session_id)
            .ok()
            .and_then(|id| SessionStore::with_default_dir().read_existing(&id).ok())
            .flatten()
            .and_then(|record| record.name);
        let input = UserPromptInput {
            session_id: &self.session_id,
            cwd: &cwd,
            permission_mode: mode.as_ref().and_then(Value::as_str).unwrap_or("default"),
            scratchpad_dir: self.scratchpad_dir.as_deref(),
            transcript_path: transcript.as_deref(),
            session_title: session_title.as_deref(),
            prompt,
        };
        let show = self.hooks.reports_progress("UserPromptSubmit", None);
        let parent = Uuid::new_v4().to_string();
        super::tool_progress::hook("UserPromptSubmit", &parent, &self.session_id, show, self.hooks.run_user_prompt(input)).await
    }
}

impl AgenticLoop {
    /// 把 hook 的內容加在對話結尾並寫入會話紀錄。只能在回合內呼叫（過長時要存檔）。
    pub(super) fn push_prompt_contexts(&self, messages: &mut Vec<Generation>, contexts: Vec<PromptContext>) {
        for context in contexts {
            let kind = if context.plain { "success" } else { "additional context" };
            let text = system_reminder::wrap(&format!("UserPromptSubmit hook {kind}: {}", stop_hook::shorten(&context.text)));
            let entry = HistoryEntry::Injected { text };
            messages.push(entry.to_generation());
            self.record_history(entry);
        }
    }
}
