//! `SessionStart` hook 的執行資料，以及內容如何寫入對話（SA-346 批次 4；REQ-309 FR-309-17）。
//!
//! 一次執行的全部內容寫成一筆紀錄；送給模型時只保留最後一筆，恢復會話時不重複送出舊內容。

use super::stop_hook;
use crate::agent::Agent;
use crate::cli_session_store::SessionStore;
use crate::history::{HistoryEntry, HistoryRecorder};
use crate::system_reminder;
use crate::tool::output_limit::store::ToolResults;
use oh_my_moda_hooks::{Hooks, PromptContext, SessionStartInput, SessionStartOutcome};
use std::path::PathBuf;
use std::sync::Arc;
use uuid::Uuid;

/// 每一筆紀錄的開頭；`system_reminder::wrap` 會先加上標記與換行。
const PREFIX: &str = "<system-reminder>\nSessionStart:";

/// 執行 hook 所需的全部資料；取得後不需要 agent 的鎖。
pub struct SessionStartHooks {
    hooks: Hooks,
    session_id: String,
    scratchpad_dir: Option<PathBuf>,
    recorder: Option<HistoryRecorder>,
    /// 過長內容的存檔位置；取得時的會話，`/clear` 與恢復之後是新的會話。
    tool_results: Arc<ToolResults>,
    source: &'static str,
    model: Option<String>,
}

impl Agent {
    /// 沒有符合的 hook 時為 `None`。`model` 只在互動模式提供（同 Claude Code）。
    pub fn session_start_hooks(&self, session_id: String, source: &'static str, model: Option<String>) -> Option<SessionStartHooks> {
        let hooks = agent_hooks(self);
        hooks.has_session_start(source).then(|| SessionStartHooks {
            hooks,
            session_id: hook_session_id(self, session_id),
            scratchpad_dir: self.scratchpad_dir.clone(),
            recorder: self.history_recorder.clone(),
            tool_results: Arc::clone(&self.tool_results),
            source,
            model,
        })
    }

    /// 啟動時的來源：已有對話為 `resume`，否則為 `startup`。
    pub fn session_start_source(&self) -> &'static str {
        let resumed = self.history_recorder.as_ref().is_some_and(|r| !r.full_snapshot().is_empty());
        if resumed { "resume" } else { "startup" }
    }
}

/// 給 `SessionStart` 與 `SessionEnd` 共用：從 agent 取得設定、外掛與代理定義的 hook。
pub(super) fn agent_hooks(agent: &Agent) -> Hooks {
    Hooks::new(agent.settings.as_ref().clone())
        .with_plugins(agent.plugin_hooks())
        .with_agent(agent.agent_hooks())
}

/// hook 收到的會話 ID；agent 沒有會話時用 `fallback`。
pub(super) fn hook_session_id(agent: &Agent, fallback: String) -> String {
    agent.event_session_id.clone().or_else(|| agent.session_id.map(|id| id.to_string())).unwrap_or(fallback)
}

impl SessionStartHooks {
    /// 執行 hook。內容尚未寫入對話，由呼叫端在送出訊息之前呼叫 [`Self::record`]。
    pub async fn run(&self) -> SessionStartOutcome {
        let cwd = crate::exec_cwd::current().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
        let transcript = self.recorder.as_ref().and_then(HistoryRecorder::transcript_path);
        let title = Uuid::parse_str(&self.session_id)
            .ok()
            .and_then(|id| SessionStore::with_default_dir().read_existing(&id).ok())
            .flatten()
            .and_then(|record| record.name);
        let input = SessionStartInput {
            session_id: &self.session_id,
            cwd: &cwd,
            scratchpad_dir: self.scratchpad_dir.as_deref(),
            transcript_path: transcript.as_deref(),
            source: self.source,
            model: self.model.as_deref(),
            session_title: title.as_deref(),
        };
        self.hooks.run_session_start(input).await
    }

    /// 把內容寫入對話；須在回合開始之前呼叫，內容才會排在使用者的訊息之前。
    pub fn record(&self, contexts: &[PromptContext]) {
        let Some(recorder) = self.recorder.as_ref().filter(|_| !contexts.is_empty()) else { return };
        let parts = contexts.iter().map(|context| {
            let kind = if context.plain { "success" } else { "additional context" };
            system_reminder::wrap(&format!("SessionStart:{} hook {kind}: {}", self.source, stop_hook::shorten_into(&context.text, Some(&self.tool_results))))
        });
        recorder.record(HistoryEntry::Injected { text: parts.collect::<Vec<_>>().join("\n") });
    }
}

/// 只保留最後一次執行的內容。
pub(crate) fn keep_latest(entries: &mut Vec<HistoryEntry>) {
    let is_start = |e: &HistoryEntry| matches!(e, HistoryEntry::Injected { text } if text.starts_with(PREFIX));
    let last = entries.iter().rposition(is_start);
    let mut at = 0..;
    entries.retain(|entry| at.next() == last || !is_start(entry));
}

#[cfg(test)]
mod tests;
