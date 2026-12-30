//! `PostToolUse`、`PostToolUseFailure` hook 的執行、判定與合併（SA-346；REQ-309；command 與 HTTP hook 共用）。
//!
//! 工具已經執行完，hook 不能撤銷，只能把內容送給模型，或（`PostToolUse`）結束回合。
//! 符合的 hook 並行執行，全部完成後依設定順序合併。輸出的解析與 Stop 相同，見 `stop.rs`。
use super::failure::{HookFailure, display_name};
use super::stop::{self, StopOutcome};
use super::{HookOutcome, Hooks, claude_tool_name, non_empty, tool_input};
use oh_my_moda_config::settings::HookCommand;
use serde_json::{Value, json};
use std::path::Path;
use std::time::Duration;

const SUCCESS: &str = "PostToolUse";
const FAILURE: &str = "PostToolUseFailure";
/// Claude Code 有、ommd 尚未支援的輸出欄位（SA-346 批次 1c）。無聲忽略會讓遮蔽用的 hook 看似有效。
const UNSUPPORTED_OUTPUT: [&str; 2] = ["updatedToolOutput", "updatedMCPToolOutput"];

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
    /// 要印到 stderr 的警告，每個 hook 每個會話只有一次。
    pub warnings: Vec<String>,
    /// `updatedToolOutput` / `updatedMCPToolOutput` 的原始值；依設定順序，最後一個有效的改寫生效（SA-346 批次 1c）。
    pub updated_output: Option<Value>,
}

#[derive(Debug, Default)]
struct Verdict {
    outcome: StopOutcome,
    failure: Option<String>,
    warning: Option<String>,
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
            let Verdict { outcome, failure, warning } = judge(event, hook, outcome);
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
            if let Some(updated) = outcome.updated_output.clone() {
                merged.updated_output = Some(updated);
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
    if let Some(stderr) = exit2 {
        // stdout 有合法的 `block` 時採用它的理由，不用 stderr（同 Claude Code）。
        let mut outcome = parsed.unwrap_or_default();
        if outcome.reasons.is_empty() {
            outcome.reasons.push(non_empty(stderr).unwrap_or_else(|| "No stderr output".to_string()));
        }
        return Verdict { outcome, warning: warning(event, hook, &stdout), ..Default::default() };
    }
    let outcome = match (parsed, failure) {
        (Err(problem), None) => return failed(hook, HookFailure::InvalidOutput(problem)),
        (Err(_), Some(failure)) => return failed(hook, failure),
        (Ok(outcome), None) => outcome,
        (Ok(outcome), Some(failure)) => {
            // 其他結束碼：合法的判定照樣採用；設了 `onFailure: "block"` 時，只有 `additionalContext` 仍算失敗。
            let only_context = !outcome.end && outcome.reasons.is_empty();
            if only_context && (outcome.contexts.is_empty() || failure.blocking_detail(hook).is_some()) {
                return failed(hook, failure);
            }
            outcome
        }
    };
    Verdict { warning: warning(event, hook, &stdout), outcome, failure: None }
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

/// 輸出看似有作用、實際沒有採用的地方。
fn warning(event: &str, hook: &HookCommand, stdout: &str) -> Option<String> {
    let problem = if stop::is_mixed_block(stdout) {
        "the output is not a single JSON object; its \"block\" decision is ignored".to_string()
    } else {
        let output = serde_json::from_str::<Value>(stdout.trim()).ok()?;
        let fields = output.get("hookSpecificOutput").filter(|f| f["hookEventName"] == event && event == SUCCESS)?;
        let field = UNSUPPORTED_OUTPUT.iter().find(|key| fields.get(**key).is_some_and(|v| !v.is_null()))?;
        format!("{field} is not supported by ommd yet; the model receives the original tool output")
    };
    Some(format!("warning: {event} hook [{}]: {problem}", display_name(hook)))
}

#[cfg(test)]
mod tests;
