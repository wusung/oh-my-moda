//! `PostToolUse`、`PostToolUseFailure` hook 的執行、判定與合併（SA-346；REQ-309；command 與 HTTP hook 共用）。
//!
//! 工具已經執行完，hook 不能撤銷，只能把內容送給模型，或（`PostToolUse`）結束回合。
//! 符合的 hook 並行執行，全部完成後依設定順序合併。輸出的解析與 Stop 相同，見 `stop.rs`。
mod rewrite;

use super::failure::{HookFailure, display_name};
use super::stop::{self, StopOutcome};
use super::{HookOutcome, Hooks, claude_tool_name, non_empty, tool_input};
use oh_my_moda_config::settings::HookCommand;
pub use rewrite::OutputRewrite;
use serde_json::{Value, json};
use std::path::Path;
use std::time::Duration;

const SUCCESS: &str = "PostToolUse";
const FAILURE: &str = "PostToolUseFailure";

/// 執行 hook 的環境；同一會話的每次呼叫都相同。
#[derive(Debug, Clone, Copy, Default)]
pub struct PostToolSession<'a> {
    pub session_id: &'a str,
    pub cwd: &'a str,
    pub scratchpad_dir: Option<&'a Path>,
    /// 會話紀錄檔；沒有存檔時不提供。
    pub transcript_path: Option<&'a Path>,
    pub permission_mode: &'a str,
    /// 在子代理內執行時的（代號, 類型）。
    pub agent: Option<(&'a str, &'a str)>,
}

/// 一次已執行完的工具呼叫。
#[derive(Debug, Clone, Copy)]
pub struct FinishedTool<'a> {
    pub name: &'a str,
    /// 實際執行的參數（ommd 的欄位名稱）。
    pub input: &'a Value,
    pub id: &'a str,
    /// 工具本身的執行時間，不含詢問權限與 hook。
    pub duration: Duration,
    /// `Ok` 為 `tool_response`，`Err` 為 `error`；決定觸發哪一個事件。
    pub result: Result<&'a Value, &'a str>,
}

/// 合併後的結果，依設定順序排列。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PostToolOutcome {
    /// `continue: false` 的原因：結束回合，優先於 `blocks` 與 `contexts`。`PostToolUseFailure` 不適用（同 Claude Code）。
    pub stop: Option<String>,
    /// `block`、exit 2 或設了 `onFailure: "block"` 的失敗：`from command: "<命令>": <原因>`。
    pub blocks: Vec<String>,
    /// `additionalContext`。
    pub contexts: Vec<String>,
    /// 不送給模型的失敗，格式同 `PreToolUse`；由呼叫端顯示。
    pub failures: Vec<String>,
    /// 要印到 stderr 的警告。
    pub warnings: Vec<String>,
    /// 取代工具結果的內容；最後一個符合工具結構的生效，與 `stop`、`blocks` 無關。
    pub rewrites: Vec<OutputRewrite>,
    /// 頂層 `systemMessage` 的內容；每個 hook 各顯示一則，依設定順序（SA-346 批次 1c）。
    pub system_messages: Vec<String>,
}

#[derive(Debug, Default)]
struct Verdict {
    outcome: StopOutcome,
    failure: Option<String>,
    /// 每個 hook 每個會話只顯示一次。
    warning: Option<String>,
    /// 取代結果的欄位與內容；`Err` 是不採用的原因，每次都警告。
    rewrite: Option<(&'static str, Result<Value, String>)>,
}

/// 成功或失敗時觸發的事件。
pub fn event_name(failed: bool) -> &'static str {
    if failed { FAILURE } else { SUCCESS }
}

impl Hooks {
    /// 工具執行完後是否可能有 hook 要執行；沒有時呼叫端不必準備輸入（NFR-309-01）。
    pub fn has_post_tool(&self, tool: &str) -> bool {
        let tool = claude_tool_name(tool);
        let configured = |event: &str| {
            self.settings.hooks.hooks.contains_key(event)
                || self.plugins.iter().any(|p| p.groups.iter().any(|(group_event, _)| group_event == event))
        };
        [SUCCESS, FAILURE].iter().any(|event| configured(event) && !self.matching_hooks(event, &tool).is_empty())
    }

    /// 執行符合的 hook 並合併結果。
    pub async fn run_post_tool(&self, session: PostToolSession<'_>, call: FinishedTool<'_>) -> PostToolOutcome {
        let event = event_name(call.result.is_err());
        let tool = claude_tool_name(call.name);
        let matched = self.matching_hooks(event, &tool);
        if matched.is_empty() {
            return PostToolOutcome::default();
        }
        let context = payload(event, &tool, session, call);
        let runs = matched.iter().map(|m| self.run_handler(event, m, &context, self.heartbeat_enabled));
        let mut merged = PostToolOutcome::default();
        for (matched, outcome) in matched.iter().zip(futures::future::join_all(runs).await) {
            let hook = &matched.hook;
            let Verdict { outcome, failure, warning, rewrite } = judge(event, hook, outcome);
            oh_my_moda_config::debug::log_with("hooks", || {
                format!("{event}:{tool} hook {:?}: {outcome:?}, failure: {failure:?}", display_name(hook))
            });
            if outcome.end && event == SUCCESS && merged.stop.is_none() {
                merged.stop = Some(outcome.stop_reason.unwrap_or_else(|| format!("Execution stopped by {event} hook")));
            }
            let from = |reason: String| format!("from command: \"{}\": {reason}", display_name(hook));
            merged.blocks.extend(outcome.reasons.into_iter().map(from));
            merged.contexts.extend(outcome.contexts);
            merged.failures.extend(failure.map(|detail| format!("{event}:{tool} hook failed\n{detail}")));
            merged.warnings.extend(warning.filter(|text| stop::first_time(session.session_id, hook, text)));
            merged.system_messages.extend(outcome.system_messages);
            match rewrite {
                Some((field, Ok(value))) => merged.rewrites.push(OutputRewrite { hook: display_name(hook), field, value }),
                Some((field, Err(problem))) => {
                    merged.warnings.push(rewrite::ignored(event, &display_name(hook), field, &problem));
                }
                None => {}
            }
        }
        merged
    }
}

fn payload(event: &str, tool: &str, session: PostToolSession<'_>, call: FinishedTool<'_>) -> Value {
    let mut out = json!({
        "hook_event_name": event,
        "session_id": session.session_id,
        "cwd": session.cwd,
        "permission_mode": session.permission_mode,
        "tool_name": tool,
        "tool_input": tool_input::to_claude_input(call.name, call.input, Path::new(session.cwd)),
        "tool_use_id": call.id,
        "duration_ms": u64::try_from(call.duration.as_millis()).unwrap_or(u64::MAX),
    });
    for (key, path) in [("scratchpad_dir", session.scratchpad_dir), ("transcript_path", session.transcript_path)] {
        if let Some(path) = path {
            out[key] = json!(path.to_string_lossy());
        }
    }
    if let Some((id, kind)) = session.agent {
        out["agent_id"] = json!(id);
        out["agent_type"] = json!(kind);
    }
    match call.result {
        Ok(response) => out["tool_response"] = response.clone(),
        Err(error) => {
            out["error"] = json!(error);
            // 使用者中斷時工具的執行直接取消，不會觸發 hook。
            out["is_interrupt"] = json!(false);
        }
    }
    out
}

fn judge(event: &str, hook: &HookCommand, outcome: HookOutcome) -> Verdict {
    let (stdout, exit2, failure) = match outcome {
        HookOutcome::Success { stdout } => (stdout, None, None),
        HookOutcome::Exit2 { stdout, stderr } => (stdout, Some(stderr), None),
        HookOutcome::Exited { code: code @ Some(_), stdout, stderr } => {
            (stdout, None, Some(HookFailure::Failed { code, stderr }))
        }
        HookOutcome::Exited { code: None, stderr, .. } => return failed(hook, HookFailure::Failed { code: None, stderr }),
        HookOutcome::Failed { code, stderr } => return failed(hook, HookFailure::Failed { code, stderr }),
        HookOutcome::TimedOut(limit) => return failed(hook, HookFailure::TimedOut(limit)),
    };
    let parsed = stop::parse(event, &stdout);
    let rewrite = rewrite::find(event, &stdout);
    if let Some(stderr) = exit2 {
        // stdout 有合法的 `block` 時採用它的理由，不用 stderr（同 Claude Code）。
        let mut outcome = parsed.unwrap_or_default();
        if outcome.reasons.is_empty() {
            outcome.reasons.push(non_empty(stderr).unwrap_or_else(|| "No stderr output".to_string()));
        }
        return Verdict { outcome, warning: warning(event, hook, &stdout), rewrite, failure: None };
    }
    let outcome = match (parsed, failure) {
        (Err(problem), None) => return Verdict { rewrite, ..failed(hook, HookFailure::InvalidOutput(problem)) },
        (Err(_), Some(failure)) => return Verdict { rewrite, ..failed(hook, failure) },
        (Ok(outcome), None) => outcome,
        (Ok(outcome), Some(failure)) => {
            // 其他結束碼：合法的判定照樣採用；設了 `onFailure: "block"` 時，只有 `additionalContext` 或取代的結果仍算失敗。
            // 算失敗時仍取代結果，否則遮蔽用的 hook 會洩漏原本的內容。
            let decided = outcome.end || !outcome.reasons.is_empty();
            let empty = outcome.contexts.is_empty() && !matches!(rewrite, Some((_, Ok(_))));
            if !decided && (empty || failure.blocking_detail(hook).is_some()) {
                // `systemMessage` 不算判定：照樣顯示，也照樣回報失敗。
                let mut verdict = Verdict { rewrite, ..failed(hook, failure) };
                verdict.outcome.system_messages = outcome.system_messages;
                return verdict;
            }
            outcome
        }
    };
    Verdict { warning: warning(event, hook, &stdout), outcome, failure: None, rewrite }
}

/// 設了 `onFailure: "block"` 時把失敗說明送給模型，否則只給使用者看。
fn failed(hook: &HookCommand, failure: HookFailure) -> Verdict {
    match failure.blocking_detail(hook) {
        Some(reason) => {
            Verdict { outcome: StopOutcome { reasons: vec![reason], ..Default::default() }, ..Default::default() }
        }
        None => Verdict { failure: Some(failure.detail()), ..Default::default() },
    }
}

/// `block` 前後夾雜文字，因此沒有採用。
fn warning(event: &str, hook: &HookCommand, stdout: &str) -> Option<String> {
    stop::is_mixed_block(stdout).then(|| {
        let hook = display_name(hook);
        format!("warning: {event} hook [{hook}]: the output is not a single JSON object; its \"block\" decision is ignored")
    })
}

#[cfg(test)]
mod tests;
