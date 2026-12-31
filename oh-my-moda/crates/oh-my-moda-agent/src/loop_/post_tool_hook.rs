//! 工具執行完後的 `PostToolUse`、`PostToolUseFailure` hook（SA-346；REQ-309）。
//!
//! 只有真正執行過的工具會觸發；被拒絕、不存在或參數不正確的呼叫不會。
//! hook 的內容與 PreToolUse 的 `additionalContext` 一樣，等整批工具結果都加入後才送出（見 `hook_context.rs`）。

mod response;
mod rewrite;

use super::stop_hook::{self, StopState};
use super::{updated_input, AgenticLoop};
use crate::terminal_text::strip_terminal_controls;
use crate::tool::bash::tasks::{current_starter, Starter};
use crate::tool::file_access::FileTarget;
use crate::tool::skill::{SkillTool, SKILL_TOOL_NAME};
use crate::tool::Tool;
use crate::{live_reply, system_reminder, tool_render};
use oh_my_moda_hooks::hook::post_tool::event_name;
use oh_my_moda_hooks::{claude_tool_name, FinishedTool, PostToolSession};
use oh_my_moda_model::traits::{Generation, ToolCall};
use response::FileBefore;
use rewrite::{Kept, Rewritten};
use serde_json::{json, Value};
use std::path::PathBuf;
use std::time::{Duration, Instant};

/// 執行前保留的內容；只在有 hook 可能符合時建立（NFR-309-01）。
pub(super) struct Watched {
    /// 送給 hook 的參數。
    input: Value,
    /// 檔案路徑換成絕對路徑的參數，用於 `tool_response`。
    opened: Value,
    file: FileBefore,
    /// 參數沒有通過工具的檢查：執行失敗時不算執行過（同 Claude Code）。
    invalid: bool,
    started: Instant,
}

/// 執行完、等待送給 hook 的呼叫。
pub(super) struct Finished {
    input: Value,
    duration: Duration,
    result: Result<Value, String>,
    kept: Kept,
}

/// 要求結束回合的 hook。
pub(super) struct HookStop {
    /// `PostToolUse:<工具>` 或 `PreToolUse:<工具>`。
    pub(super) source: String,
    pub(super) reason: String,
}

impl HookStop {
    pub(super) fn new(source: String, reason: String) -> Self {
        Self { source, reason }
    }
}

/// 送給 hook 的會話資料；`PostToolUse` 與 `PermissionRequest` 共用。
pub(super) struct HookSession {
    id: String,
    cwd: String,
    scratchpad: Option<PathBuf>,
    transcript: Option<PathBuf>,
    mode: String,
    /// 子代理的 id 與類型。
    pub(crate) agent: Option<(String, String)>,
}

impl HookSession {
    pub(super) fn input(&self) -> PostToolSession<'_> {
        PostToolSession {
            session_id: &self.id,
            cwd: &self.cwd,
            scratchpad_dir: self.scratchpad.as_deref(),
            transcript_path: self.transcript.as_deref(),
            permission_mode: &self.mode,
            agent: self.agent.as_ref().map(|(id, kind)| (id.as_str(), kind.as_str())),
        }
    }

    /// 子代理的 id 與類型；主會話為 None（SA-346）。
    pub(super) fn agent(&self) -> Option<(&str, &str)> {
        self.agent.as_ref().map(|(id, kind)| (id.as_str(), kind.as_str()))
    }
}

impl AgenticLoop {
    pub(super) fn hook_session(&self) -> HookSession {
        let mode = serde_json::to_value(self.plan_mode.get()).ok();
        let agent = match current_starter() {
            Starter::Subagent(id) if self.is_subagent => {
                Some((id.to_string(), self.agent_type.as_deref().unwrap_or("default").to_string()))
            }
            _ => None,
        };
        HookSession {
            id: self.session_id().to_string(),
            cwd: crate::exec_cwd::current().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default(),
            scratchpad: self.scratchpad_dir.clone(),
            transcript: self.history_recorder.as_ref().and_then(|r| r.transcript_path()),
            mode: mode.as_ref().and_then(Value::as_str).unwrap_or("default").to_string(),
            agent,
        }
    }

    /// 工具執行前呼叫；沒有 hook 會符合時回 `None`。
    pub(super) fn watch_tool(&self, tool: &dyn Tool, name: &str, args: &Value, target: Option<&FileTarget>) -> Option<Watched> {
        if !self.hooks.has_post_tool(name) {
            return None;
        }
        let file = FileBefore::read(name, args, target);
        let invalid = file.edit_refused()
            || (!name.starts_with("mcp__") && !updated_input::fits(&tool.input_schema(), args))
            || (name == SKILL_TOOL_NAME
                && tool.as_any().downcast_ref::<SkillTool>().is_some_and(|skill| skill.resolve_call(args).is_err()));
        let input = target.map_or_else(|| args.clone(), |t| t.gate_args(args));
        let opened = target.map_or_else(|| args.clone(), |t| t.opened_args(args));
        Some(Watched { input, opened, file, invalid, started: Instant::now() })
    }

    /// 工具執行完後呼叫 hook，保留要送給模型的內容。`Some` 是取代工具結果的內容。
    pub(super) async fn run_post_tool_hooks(&mut self, call: &ToolCall, finished: Finished, render: bool) -> Option<Rewritten> {
        let session = self.hook_session();
        let Finished { input, duration, result, kept } = finished;
        let result = result.as_ref().map_err(String::as_str);
        let done = FinishedTool { name: &call.name, input: &input, id: &call.id, duration, result };
        let event = event_name(result.is_err());
        let show = !self.is_subagent && self.hooks.reports_progress(event, Some(&call.name));
        let run = self.hooks.run_post_tool(session.input(), done);
        let outcome = super::tool_progress::hook(event, &call.id, &self.session_id, show, run).await;
        let (accepted, refused) = rewrite::select(&call.name, outcome.rewrites);
        for warning in outcome.warnings.iter().chain(&refused) {
            oh_my_moda_config::terminal_output::print(|| eprintln!("{}", strip_terminal_controls(warning)));
        }
        let rewritten = accepted.map(|value| rewrite::build(self.tools.get(&call.name).map(|t| t.as_ref()), &call.name, &value, &kept));
        let source = format!("{}:{}", event_name(result.is_err()), claude_tool_name(&call.name));
        if render {
            self.erase_parent_spinner();
            outcome.failures.iter().for_each(|notice| tool_render::render_notice(notice));
        }
        self.show_system_messages(&outcome.system_messages, &source, render);
        if let Some(reason) = outcome.stop {
            let reason = strip_terminal_controls(&reason);
            self.hold_hook_text(&format!("{source} hook stopped continuation (tool call {}): {reason}", call.id));
            self.hook_stop.get_or_insert(HookStop::new(source, reason));
            return rewritten;
        }
        for block in &outcome.blocks {
            let shown = stop_hook::shorten(&strip_terminal_controls(block));
            if render {
                tool_render::render_hook_note(&format!("{source} hook reported a problem\n{shown}"));
            }
            self.hold_hook_text(&format!("{source} hook blocking error (tool call {}) {shown}", call.id));
        }
        for context in &outcome.contexts {
            let shown = stop_hook::shorten(context);
            self.hold_hook_text(&format!("{source} hook additional context (tool call {}): {shown}", call.id));
        }
        rewritten
    }

    pub(super) fn hold_hook_text(&self, text: &str) {
        self.hook_contexts.lock().unwrap().push(system_reminder::wrap(text));
    }

    /// 顯示 hook 的 `systemMessage`：互動模式印 `<來源> says: <訊息>`，stream-json 送出事件，
    /// `-p` 的純文字與 json 輸出沒有。不送給模型，不寫進會話紀錄。
    pub(super) fn show_system_messages(&mut self, messages: &[String], source: &str, render: bool) {
        for message in messages {
            let content = format!("{source} says: {}", strip_terminal_controls(message));
            if render {
                tool_render::render_hook_note(&content);
            }
            self.emit(json!({
                "type": "system",
                "subtype": "informational",
                "content": content,
                "level": "notice",
                "uuid": uuid::Uuid::new_v4().to_string(),
                "session_id": self.session_id,
            }));
        }
    }

    /// 一批工具結果都已加入 `messages` 後呼叫：依序附上 hook 的內容與核准時的說明（SA-355 commit 2），
    /// 不插在兩個工具結果之間。`Some` 是回合的輸出：有 hook 要求結束，不再請求模型。
    pub(super) async fn finish_tool_batch(
        &mut self,
        messages: &mut Vec<Generation>,
        text: &str,
        state: &StopState,
    ) -> Result<Option<String>, anyhow::Error> {
        self.flush_hook_contexts(messages);
        self.flush_pending_amend(messages);
        let Some(HookStop { source, reason }) = self.hook_stop.take() else {
            self.compact_mid_turn(messages).await?;
            return Ok(None);
        };
        self.push_skill_contents(messages);
        if self.render_tool_events {
            self.erase_parent_spinner();
            tool_render::render_hook_note(&format!("{source} hook stopped the turn: {reason}"));
        } else {
            oh_my_moda_config::terminal_output::print(|| eprintln!("ommd: a {source} hook ended the turn: {reason}"));
        }
        if self.tool_events_visible() {
            live_reply::mark_shown(text); // 工具執行前已顯示
        }
        // `-p` 不輸出工具執行前的文字（同 Claude Code）；子代理以它作為回報。
        let returned = self.tool_events_visible() || state.streamed || self.is_subagent;
        Ok(Some(if returned { text.to_string() } else { String::new() }))
    }
}

impl Watched {
    /// 工具一執行完就呼叫，時間不含之後的處理。`None`：這次呼叫不觸發 hook。
    pub(super) fn finish(self, name: &str, result: &Value, is_error: bool) -> Option<Finished> {
        let duration = self.started.elapsed();
        if self.invalid && is_error {
            return None;
        }
        let kept = Kept::new(result);
        let result = match response::failure(name, &self.input, result, is_error) {
            Some(error) => Err(error),
            None => Ok(response::success(name, &self.opened, result, &self.file)),
        };
        Some(Finished { input: self.input, duration, result, kept })
    }
}
