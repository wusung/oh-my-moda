//! Stop hook 的執行、判定與合併（D-202；REQ-004 FR-004-11、13；command 與 HTTP hook 共用）。
//!
//! 全部 hook 執行完才合併。只採用整個 stdout 是一個 JSON 物件、欄位型別正確的輸出。
use super::decision::parse_stdout_json;
use super::failure::display_name;
use super::{HookOutcome, Hooks, format_hook_failure, missing_script, non_empty, timeout_detail};
use oh_my_moda_config::settings::HookCommand;
use serde_json::{Map, Value, json};
use std::collections::HashSet;
use std::path::Path;
use std::sync::Mutex;

const EVENT: &str = "Stop";

/// Stop hook 收到的內容。
#[derive(Debug, Clone, Copy, Default)]
pub struct StopInput<'a> {
    pub session_id: &'a str,
    pub cwd: &'a str,
    pub scratchpad_dir: Option<&'a Path>,
    /// 本回合已因 Stop hook 繼續過。
    pub active: bool,
    /// 模型剛才的回答。
    pub last_message: &'a str,
}

/// 合併後的結果，依設定順序排列。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StopOutcome {
    /// `continue: false`：結束回合，優先於 `reasons` 與 `contexts`。
    pub end: bool,
    pub stop_reason: Option<String>,
    /// `block` 或 exit 2 的理由。
    pub reasons: Vec<String>,
    /// `additionalContext`。
    pub contexts: Vec<String>,
    /// 頂層 `systemMessage` 的內容；每個 hook 各顯示一則，依設定順序（SA-346 批次 1c）。
    pub system_messages: Vec<String>,
}

impl StopOutcome {
    /// 是否要求繼續對話。
    pub fn continues(&self) -> bool {
        !self.end && !(self.reasons.is_empty() && self.contexts.is_empty())
    }
}

/// 一個 hook 的結果。
#[derive(Debug, Default)]
struct Verdict {
    outcome: StopOutcome,
    /// 不阻擋的失敗細節。
    failure: Option<String>,
    /// `block` 前後夾雜文字，因此沒有採用（OQ-2）。
    mixed_block: bool,
}

impl Hooks {
    /// 執行全部 Stop hook 並合併結果；不套用 matcher。
    pub async fn run_stop(&self, input: StopInput<'_>) -> StopOutcome {
        let mut context = json!({
            "hook_event_name": EVENT,
            "session_id": input.session_id,
            "cwd": input.cwd,
            "stop_hook_active": input.active,
            "last_assistant_message": input.last_message,
        });
        // REQ-197-06(a)：Stop 同樣帶 `scratchpad_dir`（OQ-6 已裁決：Stop 一併帶）。
        if let Some(dir) = input.scratchpad_dir {
            context["scratchpad_dir"] = json!(dir.to_string_lossy());
        }
        let mut merged = StopOutcome::default();
        for matched in self.matching_hooks(EVENT, "") {
            let outcome = self.run_handler(EVENT, &matched, &context, self.heartbeat_enabled).await;
            let verdict = judge(outcome, matched.plugin.is_some());
            for warning in warnings(input.session_id, &matched.hook, &verdict) {
                eprintln!("{warning}");
            }
            let StopOutcome { end, stop_reason, reasons, contexts, system_messages } = verdict.outcome;
            merged.end |= end;
            merged.stop_reason = merged.stop_reason.or(stop_reason);
            merged.reasons.extend(reasons);
            merged.contexts.extend(contexts);
            merged.system_messages.extend(system_messages);
        }
        merged
    }
}

fn judge(outcome: HookOutcome, from_plugin: bool) -> Verdict {
    let (stdout, exit2, failure) = match outcome {
        HookOutcome::Success { stdout } => (stdout, None, None),
        HookOutcome::Exit2 { stdout, stderr } if missing_script::is_missing_script(EVENT, from_plugin, &stdout, &stderr) => {
            return failed(Some(2), stderr);
        }
        HookOutcome::Exit2 { stdout, stderr } => (stdout, Some(stderr), None),
        HookOutcome::Exited { code: code @ Some(_), stdout, stderr } => (stdout, None, failed(code, stderr).failure),
        HookOutcome::Exited { code: None, stderr, .. } => return failed(None, stderr),
        HookOutcome::Failed { code, stderr } => return failed(code, stderr),
        HookOutcome::TimedOut(limit) => return failed(None, timeout_detail(limit)),
    };
    let (mut outcome, problem) = match parse(EVENT, &stdout) {
        Ok(outcome) => (outcome, None),
        Err(problem) => (StopOutcome::default(), Some(format!("(invalid output): {problem}"))),
    };
    if let Some(stderr) = exit2 {
        let reason = non_empty(stderr);
        if reason.is_some() || outcome.reasons.is_empty() {
            outcome.reasons.insert(0, reason.unwrap_or_else(|| "blocked by Stop hook (exit 2)".to_string()));
        }
    }
    // 合法的判定在其他結束碼時照樣採用，不算失敗。
    let decided = outcome.end || outcome.continues();
    let mixed_block = !decided && is_mixed_block(&stdout);
    Verdict { failure: problem.or(failure.filter(|_| !decided)), mixed_block, outcome }
}

fn failed(code: Option<i32>, stderr: String) -> Verdict {
    let summary = format_hook_failure(code, &stderr);
    let detail = non_empty(stderr).unwrap_or_else(|| "no stderr".to_string());
    Verdict { failure: Some(format!("({summary}): {detail}")), ..Default::default() }
}

/// 要印給使用者的警告；夾雜文字的警告每個 hook 每個會話只有一次。
fn warnings(session_id: &str, hook: &HookCommand, verdict: &Verdict) -> Vec<String> {
    let mut out: Vec<String> = verdict.failure.iter().map(|f| format!("warning: Stop hook failed {f}; ignoring")).collect();
    if verdict.mixed_block {
        let text = format!(
            "warning: Stop hook [{}]: the output is not a single JSON object; its \"block\" decision is ignored",
            display_name(hook)
        );
        if first_time(session_id, hook, &text) {
            out.push(text);
        }
    }
    out
}

/// 這個 hook 在這個會話中是否第一次出現這則警告。
pub(super) fn first_time(session_id: &str, hook: &HookCommand, text: &str) -> bool {
    static WARNED: Mutex<Option<HashSet<(String, String)>>> = Mutex::new(None);
    let mut warned = WARNED.lock().unwrap_or_else(|e| e.into_inner());
    warned.get_or_insert_with(HashSet::new).insert((session_id.to_string(), format!("{hook:?} {text}")))
}

/// 純文字沒有判定；`Err` 為欄位型別錯誤的原因，整份輸出無效。工具執行後的事件（`post_tool.rs`）共用。
pub(super) fn parse(event: &str, stdout: &str) -> Result<StopOutcome, String> {
    let Ok(Value::Object(output)) = serde_json::from_str::<Value>(stdout.trim()) else {
        return Ok(StopOutcome::default());
    };
    let end = match output.get("continue") {
        None | Some(Value::Null) => false,
        Some(Value::Bool(go_on)) => !go_on,
        Some(other) => return Err(format!("invalid continue {other}: expected a boolean")),
    };
    let stop_reason = text(&output, "stopReason")?;
    let reason = text(&output, "reason")?;
    let reasons = match output.get("decision") {
        None | Some(Value::Null) => Vec::new(),
        Some(Value::String(d)) if d == "approve" => Vec::new(),
        Some(Value::String(d)) if d == "block" => vec![reason.unwrap_or_else(|| format!("blocked by {event} hook"))],
        Some(other) => return Err(format!("invalid decision {other}: expected one of \"approve\"|\"block\"")),
    };
    let contexts = match output.get("hookSpecificOutput") {
        None | Some(Value::Null) => Vec::new(),
        Some(Value::Object(fields)) => additional_context(event, fields)?.into_iter().collect(),
        Some(_) => return Err("hookSpecificOutput: expected an object".to_string()),
    };
    let system_messages = match output.get("systemMessage") {
        None | Some(Value::Null) => Vec::new(),
        Some(Value::String(s)) => system_message(s),
        Some(other) => return Err(format!("invalid systemMessage {other}: expected a string")),
    };
    Ok(StopOutcome { end, stop_reason: stop_reason.filter(|_| end), reasons, contexts, system_messages })
}

/// 頂層 `systemMessage` 的字串；空白視同沒有（SA-346 批次 1c）。
pub(super) fn system_message(value: &str) -> Vec<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() { Vec::new() } else { vec![value.to_string()] }
}

/// `hookSpecificOutput` 的 `additionalContext`；`hookEventName` 須與事件相同（FR-004-13）。
pub(super) fn additional_context(event: &str, fields: &Map<String, Value>) -> Result<Option<String>, String> {
    let context = text(fields, "additionalContext")?;
    Ok(context.filter(|_| fields.get("hookEventName").and_then(Value::as_str) == Some(event)))
}

/// 選用的字串欄位；空白視同沒有。
fn text(fields: &Map<String, Value>, key: &str) -> Result<Option<String>, String> {
    match fields.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(s)) => Ok(Some(s.clone()).filter(|s| !s.trim().is_empty())),
        Some(other) => Err(format!("invalid {key} {other}: expected a string")),
    }
}

/// `block` 前後夾雜文字，因此沒有採用。
pub(super) fn is_mixed_block(stdout: &str) -> bool {
    serde_json::from_str::<Value>(stdout.trim()).is_err()
        && parse_stdout_json(stdout).is_some_and(|v| v.get("decision").and_then(Value::as_str) == Some("block"))
}

#[cfg(test)]
mod tests;
