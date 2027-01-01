//! 回合結束時執行 Stop hook，決定繼續對話或結束回合（REQ-004 FR-004-11～13、15；D-202）。

use super::AgenticLoop;
use crate::history::HistoryEntry;
use crate::terminal_text::strip_terminal_controls;
use crate::tool::output_limit;
use crate::tool::output_limit::store::ToolResults;
use crate::{live_reply, system_reminder, tool_render};
use oh_my_moda_hooks::{HookPaths, StopInput, StopOutcome};
use oh_my_moda_model::traits::Generation;
use std::io::Write;

/// 連續繼續的次數上限；ommd 的名稱優先（REQ-184）。
const CAP_ENV: [&str; 2] = ["OMMD_STOP_HOOK_BLOCK_CAP", "CLAUDE_CODE_STOP_HOOK_BLOCK_CAP"];
const DEFAULT_CAP: u32 = 8;
/// `additionalContext` 超過這個字元數時改存檔，只送開頭的預覽。
const CONTEXT_CHARS: usize = 10_000;
const PREVIEW_CHARS: usize = 2_000;

fn cap(lookup: impl Fn(&str) -> Option<String>) -> u32 {
    let positive = |name: &&str| lookup(name)?.trim().parse().ok().filter(|n| *n > 0);
    CAP_ENV.iter().find_map(positive).unwrap_or(DEFAULT_CAP)
}

/// 一個回合的 Stop hook 狀態。
#[derive(Default)]
pub(super) struct StopState {
    /// 本回合已因 Stop hook 繼續過。
    active: bool,
    /// 連續繼續的次數；模型呼叫工具後歸零。
    blocks: u32,
    /// `-p`：只因 `additionalContext` 而繼續時保留的回答，接在下一次回答之前（FR-004-15）。
    kept: String,
    /// 回答收到時就已交給呼叫端（`run_streaming`）。
    pub(super) streamed: bool,
}

impl StopState {
    pub(super) fn streamed() -> Self {
        Self { streamed: true, ..Self::default() }
    }

    pub(super) fn tool_called(&mut self) {
        self.blocks = 0;
    }
}

impl AgenticLoop {
    /// 模型給出最終回答後呼叫。`Some` 是回合的輸出；`None` 表示已把 hook 的回饋加入 `messages`，要再請求一次。
    pub(super) async fn finish_turn(&mut self, generation: &Generation, messages: &mut Vec<Generation>, state: &mut StopState) -> Option<String> {
        let cwd = crate::exec_cwd::current().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
        let hook_session = self.hook_session();
        let agent = hook_session
            .agent()
            .map(|(id, kind)| (id.to_string(), kind.to_string()));
        let event = if agent.is_some() { "SubagentStop" } else { "Stop" };
        drop(hook_session);
        let transcript = self.history_recorder.as_ref().and_then(|r| r.transcript_path());
        let (transcript_path, agent_transcript) = match &agent {
            Some(_) => (
                transcript.as_ref().and_then(|p| crate::subagent::transcript::main_session(p)),
                transcript,
            ),
            None => (transcript, None),
        };
        let input = StopInput {
            session_id: self.session_id(),
            cwd: &cwd,
            paths: HookPaths {
                scratchpad_dir: self.scratchpad_dir.as_deref(),
                transcript_path: transcript_path.as_deref(),
                agent: agent.as_ref().map(|(id, kind)| (id.as_str(), kind.as_str())),
            },
            active: state.active,
            last_message: &generation.text,
            agent_transcript: agent_transcript.as_deref(),
        };
        let show = !self.is_subagent && self.hooks.reports_progress("Stop", None);
        let parent = uuid::Uuid::new_v4().to_string();
        let outcome = super::tool_progress::hook("Stop", &parent, self.session_id(), show, self.hooks.run_stop(input)).await;
        self.record_assistant(generation);
        // systemMessage：互動模式顯示，stream-json 送出事件，-p 純文字不輸出。
        self.show_system_messages(&outcome.system_messages, event, self.tool_events_visible());
        if outcome.end {
            return Some(self.end_by_hook(generation, outcome, state, event));
        }
        let answer = format!("{}{}", state.kept, generation.text);
        if !outcome.continues() {
            return Some(answer);
        }
        let limit = cap(|name| std::env::var(name).ok());
        if state.blocks >= limit {
            oh_my_moda_config::terminal_output::print(|| eprintln!(
                "warning: {event} hook blocked the stop {} times in a row (limit {limit}); forcing stop. \
                 Let the hook allow the stop when `stop_hook_active` is true in its input, or change the limit with {}.",
                state.blocks + 1,
                CAP_ENV[1]
            ));
            return Some(answer);
        }
        state.blocks += 1;
        state.active = true;
        if self.tool_events_visible() {
            tool_render::render_assistant_text(&generation.text);
        } else {
            // 因 `block` 或 exit 2 而繼續時，捨棄到目前為止的回答。
            state.kept = if outcome.reasons.is_empty() { answer } else { String::new() };
        }
        messages.push(HistoryEntry::Assistant {
            text: generation.text.clone(),
            usage: None,
            tool_calls: Vec::new(),
            thinking: generation.thinking.clone(),
        }.to_generation());
        self.push_feedback(messages, outcome, event);
        None
    }

    /// `continue: false`：`stopReason` 顯示給使用者並留在對話中。
    fn end_by_hook(&self, generation: &Generation, outcome: StopOutcome, state: &StopState, event: &str) -> String {
        let reason = outcome.stop_reason.map(|r| strip_terminal_controls(&r));
        if let Some(reason) = &reason {
            let text = system_reminder::wrap(&format!("{event} hook stopped continuation: {reason}"));
            self.record_history(HistoryEntry::Injected { text });
        }
        let detail = reason.map(|r| format!(": {r}")).unwrap_or_default();
        if self.tool_events_visible() {
            // 先顯示回答再顯示原因；呼叫端看到回答已顯示，就不會再印一次。
            tool_render::render_assistant_text(&generation.text);
            tool_render::render_hook_note(&format!("{event} hook stopped the turn{detail}"));
            live_reply::mark_shown(&generation.text);
            return generation.text.clone();
        }
        if outcome.reasons.is_empty() || state.streamed || self.is_subagent {
            return format!("{}{}", state.kept, generation.text);
        }
        oh_my_moda_config::terminal_output::print(|| eprintln!("ommd: a {event} hook ended the turn, so the answer was not printed{detail}"));
        String::new()
    }

    /// 理由在前、`additionalContext` 在後；都寫入會話紀錄，恢復會話時不重新執行 hook。
    fn push_feedback(&self, messages: &mut Vec<Generation>, outcome: StopOutcome, event: &str) {
        let visible = self.tool_events_visible();
        let mut texts = Vec::new();
        for reason in outcome.reasons {
            let reason = strip_terminal_controls(&reason);
            if visible {
                tool_render::render_hook_note(&format!("{event} hook reported a problem\n{reason}"));
            }
            texts.push(reason);
        }
        for context in outcome.contexts {
            let shown = shorten(&context);
            if visible {
                tool_render::render_hook_note(&format!("{event} hook says: {shown}"));
            }
            texts.push(system_reminder::wrap(&format!("{event} hook additional context: {shown}")));
        }
        for text in texts {
            let entry = HistoryEntry::Injected { text };
            messages.push(entry.to_generation());
            self.record_history(entry);
        }
    }
}

/// 過長的內容存入會話目錄，改為檔案路徑與開頭的預覽。
pub(super) fn shorten(context: &str) -> String {
    shorten_into(context, output_limit::current().as_ref().map(|c| c.results.as_ref()))
}

/// 同 [`shorten`]，存檔位置由呼叫端提供；回合開始之前沒有 [`output_limit::current`]（D-420）。
pub(super) fn shorten_into(context: &str, results: Option<&ToolResults>) -> String {
    let chars = context.chars().count();
    if chars <= CONTEXT_CHARS {
        return context.to_string();
    }
    let preview: String = context.chars().take(PREVIEW_CHARS).collect();
    let saved = results.ok_or_else(|| "no session directory".to_string()).and_then(|results| {
        results.save("hook", |file| file.write_all(context.as_bytes())).map_err(|e| e.to_string())
    });
    let place = match saved {
        Ok(path) => format!("Full content saved to: {}", path.display()),
        Err(e) => format!("The full content could not be saved: {e}"),
    };
    format!("The content is too long ({chars} characters). {place}\n\nPreview (first {PREVIEW_CHARS} characters):\n{preview}")
}

#[cfg(test)]
mod tests;
