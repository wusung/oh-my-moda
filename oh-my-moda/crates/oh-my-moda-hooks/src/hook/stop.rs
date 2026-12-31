//! Stop hook 的執行、判定與合併（D-202；REQ-004 FR-004-11、13；command 與 HTTP hook 共用）。
//!
//! 全部 hook 執行完才合併。只採用整個 stdout 是一個 JSON 物件、欄位型別正確的輸出。
use super::decision::parse_stdout_json;
use super::failure::display_name;
use super::{
    HookOutcome, HookPaths, Hooks, format_hook_failure, missing_script, non_empty, timeout_detail,
};
use oh_my_moda_config::settings::HookCommand;
use serde_json::{Map, Value, json};
use std::path::Path;
use std::sync::Mutex;

/// 事件名稱：子代理的結束為 `SubagentStop`，主會話為 `Stop`。
fn event(input: &StopInput) -> &'static str {
    if input.paths.agent.is_some() {
        "SubagentStop"
    } else {
        "Stop"
    }
}

/// Stop / SubagentStop hook 收到的內容。
#[derive(Debug, Clone, Copy, Default)]
pub struct StopInput<'a> {
    pub session_id: &'a str,
    pub cwd: &'a str,
    pub paths: HookPaths<'a>,
    /// 本回合已因 Stop hook 繼續過。
    pub active: bool,
    /// 模型剛才的回答。
    pub last_message: &'a str,
    /// 子代理的紀錄檔；主會話沒有（省略）。
    pub agent_transcript: Option<&'a Path>,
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
    /// 執行全部 Stop/SubagentStop hook 並合併結果；SubagentStop 對子代理類型套用 matcher。
    pub async fn run_stop(&self, input: StopInput<'_>) -> StopOutcome {
        let event = event(&input);
        let target = input.paths.agent.map(|(_, kind)| kind).unwrap_or("");
        let mut context = json!({
            "hook_event_name": event,
            "session_id": input.session_id,
            "cwd": input.cwd,
            "stop_hook_active": input.active,
            "last_assistant_message": input.last_message,
        });
        input.paths.add_to(&mut context);
        if let Some(path) = input.agent_transcript {
            context["agent_transcript_path"] = json!(path.to_string_lossy());
        }
        let mut merged = StopOutcome::default();
        for matched in self.matching_hooks(event, target) {
            let outcome = self.run_handler(event, &matched, &context, self.heartbeat_enabled).await;
            let verdict = judge(event, outcome, matched.plugin.is_some());
            for warning in warnings(input.session_id, event, &matched.hook, &verdict) {
                oh_my_moda_config::terminal_output::print(|| eprintln!("{warning}"));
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

fn judge(event: &str, outcome: HookOutcome, from_plugin: bool) -> Verdict {
    let (stdout, exit2, failure) = match outcome {
        HookOutcome::Success { stdout } => (stdout, None, None),
        HookOutcome::Exit2 { stdout, stderr } if missing_script::is_missing_script(event, from_plugin, &stdout, &stderr) => {
            return failed(Some(2), stderr);
        }
        HookOutcome::Exit2 { stdout, stderr } => (stdout, Some(stderr), None),
        HookOutcome::Exited { code: code @ Some(_), stdout, stderr } => (stdout, None, failed(code, stderr).failure),
        HookOutcome::Exited { code: None, stderr, .. } => return failed(None, stderr),
        HookOutcome::Failed { code, stderr } => return failed(code, stderr),
        HookOutcome::TimedOut(limit) => return failed(None, timeout_detail(limit)),
    };
    let (mut outcome, problem) = match parse(event, &stdout) {
        Ok(outcome) => (outcome, None),
        Err(problem) => (StopOutcome::default(), Some(format!("(invalid output): {problem}"))),
    };
    if let Some(stderr) = exit2 {
        let reason = non_empty(stderr);
        if reason.is_some() || outcome.reasons.is_empty() {
            outcome.reasons.insert(0, reason.unwrap_or_else(|| format!("blocked by {event} hook (exit 2)")));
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
fn warnings(session_id: &str, event: &str, hook: &HookCommand, verdict: &Verdict) -> Vec<String> {
    let mut out: Vec<String> = verdict
        .failure
        .iter()
        .map(|f| format!("warning: {event} hook failed {f}; ignoring"))
        .collect();
    if verdict.mixed_block {
        let text = format!(
            "warning: {event} hook [{}]: the output is not a single JSON object; its \"block\" decision is ignored",
            display_name(hook)
        );
        if first_time(session_id, hook, &text) {
            out.push(text);
        }
    }
    out
}

/// 清單中沒有相等項目時才加入，回傳是否新加入。以 `PartialEq` 比對，
/// 不把未遮蔽的內容另外組成字串當鍵。
pub(super) fn insert_new<T: PartialEq>(list: &mut Vec<T>, item: T) -> bool {
    if list.iter().any(|x| x == &item) {
        return false;
    }
    list.push(item);
    true
}

/// 這個 hook 在這個會話中是否第一次出現這則警告。
pub(super) fn first_time(session_id: &str, hook: &HookCommand, text: &str) -> bool {
    static WARNED: Mutex<Option<Vec<(String, HookCommand, String)>>> = Mutex::new(None);
    let mut warned = WARNED.lock().unwrap_or_else(|e| e.into_inner());
    insert_new(warned.get_or_insert_with(Vec::new), (session_id.to_string(), hook.clone(), text.to_string()))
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
    let system_messages = text(&output, "systemMessage")?.into_iter().collect();
    Ok(StopOutcome { end, stop_reason: stop_reason.filter(|_| end), reasons, contexts, system_messages })
}

/// `hookSpecificOutput` 的 `additionalContext`；`hookEventName` 須與事件相同（FR-004-13）。
pub(super) fn additional_context(event: &str, fields: &Map<String, Value>) -> Result<Option<String>, String> {
    let context = text(fields, "additionalContext")?;
    Ok(context.filter(|_| fields.get("hookEventName").and_then(Value::as_str) == Some(event)))
}

/// 選用的字串欄位；空白視同沒有。
pub(super) fn text(fields: &Map<String, Value>, key: &str) -> Result<Option<String>, String> {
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
