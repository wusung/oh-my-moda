//! `SubagentStart` 子代理啟動 hook（FR-309-22；REQ-309 第二批）。
//!
//! 子代理啟動或恢復時觸發；matcher 可限定代理類型。只能加上下文，不能阻擋：
//! `additionalContext` 加在子代理第一個提示之前；結束碼 2 只把 stderr 顯示給使用者，
//! 子代理照常啟動。
use super::{format_hook_failure, HookOutcome, HookPaths, Hooks};
use super::failure::display_name;
use oh_my_moda_config::settings::HookCommand;
use serde_json::{Value, json};
use std::time::Duration;

const EVENT: &str = "SubagentStart";

/// hook 收到的內容；`Option` 沒有值時省略該欄位。
#[derive(Debug, Clone, Copy, Default)]
pub struct SubagentStartInput<'a> {
    pub session_id: &'a str,
    pub cwd: &'a str,
    pub paths: HookPaths<'a>,
    /// 子代理代號。
    pub agent_id: &'a str,
    /// 子代理類型。
    pub agent_type: &'a str,
}

/// 合併後的結果，依設定順序排列。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SubagentStartOutcome {
    /// `additionalContext`；加在子代理第一個提示之前。
    pub contexts: Vec<String>,
    /// 頂層 `systemMessage` 的內容；每個 hook 各顯示一則，依設定順序。
    pub system_messages: Vec<String>,
    /// 不送給模型的失敗；由呼叫端顯示。
    pub failures: Vec<String>,
    /// 要印到 stderr 的警告。
    pub warnings: Vec<String>,
}

impl Hooks {
    /// 是否有符合的 `SubagentStart` hook；沒有時呼叫端不必準備輸入（NFR-309-01）。
    pub fn has_subagent_start(&self) -> bool {
        self.configured(EVENT) && !self.matching_hooks(EVENT, "").is_empty()
    }

    /// 執行全部 `SubagentStart` hook 並合併結果；不套用 matcher（呼叫端已負責比對代理類型）。
    pub async fn run_subagent_start(&self, input: SubagentStartInput<'_>) -> SubagentStartOutcome {
        let matched = self.matching_hooks(EVENT, "");
        if matched.is_empty() {
            return SubagentStartOutcome::default();
        }
        let mut context = json!({
            "hook_event_name": EVENT,
            "session_id": input.session_id,
            "cwd": input.cwd,
        });
        input.paths.add_to(&mut context);
        context["agent_id"] = json!(input.agent_id);
        context["agent_type"] = json!(input.agent_type);
        let runs = matched.iter().map(|m| self.run_handler(EVENT, m, &context, self.heartbeat_enabled));
        let mut merged = SubagentStartOutcome::default();
        for (matched, outcome) in matched.iter().zip(futures::future::join_all(runs).await) {
            let hook = &matched.hook;
            let verdict = judge(outcome);
            oh_my_moda_config::debug::log_with("hooks", || {
                format!("{EVENT} hook {:?}: {:?}", display_name(hook), verdict.failure.is_none())
            });
            merged.contexts.extend(verdict.context);
            merged.system_messages.extend(verdict.system_message);
            merged.failures.extend(verdict.failure.map(|detail| format!("{EVENT} hook failed\n{detail}")));
            merged.warnings.extend(verdict.warning);
        }
        merged
    }
}

#[derive(Debug, Default)]
struct Verdict {
    context: Option<String>,
    system_message: Option<String>,
    failure: Option<String>,
    warning: Option<String>,
}

fn judge(outcome: HookOutcome) -> Verdict {
    let (stdout, exit2, failure) = match outcome {
        HookOutcome::Success { stdout } => (stdout, None, None),
        HookOutcome::Exit2 { stdout, stderr } => (stdout, Some(stderr), None),
        HookOutcome::Exited { code: code @ Some(_), stdout, stderr } => (stdout, None, Some(format_hook_failure(code, &stderr))),
        HookOutcome::Exited { code: None, stderr, .. } => return failed(None, stderr),
        HookOutcome::Failed { code, stderr } => return failed(code, stderr),
        HookOutcome::TimedOut(limit) => return failed(None, format!("hook timed out after {:.0}s", limit.as_secs())),
    };
    // 子代理不可被阻擋：非 JSON 物件時不採用任何決策；結束碼 2 的 stderr 顯示給使用者，
    // 不當作失敗（子代理照常啟動）。
    let context = object_field(&stdout, "additionalContext");
    let system_message = object_field(&stdout, "systemMessage");
    let warning = exit2.map(|stderr| format!("{EVENT} hook exited with code 2: {}", non_empty(stderr).unwrap_or_default()));
    Verdict { context, system_message, failure: None, warning }
}

fn object_field(stdout: &str, key: &str) -> Option<String> {
    match serde_json::from_str::<Value>(stdout.trim()) {
        Ok(Value::Object(fields)) => match fields.get("hookSpecificOutput").and_then(Value::as_object) {
            None => specific_field(&fields, key),
            Some(specific) => specific_field(specific, key),
        },
        _ => None,
    }
}

fn specific_field(fields: &serde_json::Map<String, Value>, key: &str) -> Option<String> {
    fields.get(key).and_then(Value::as_str).map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
}

fn non_empty(stderr: String) -> Option<String> {
    let t = stderr.trim();
    if t.is_empty() { None } else { Some(t.to_string()) }
}

fn failed(code: Option<i32>, stderr: String) -> Verdict {
    let summary = format_hook_failure(code, &stderr);
    let detail = non_empty(stderr).unwrap_or_else(|| "no stderr".to_string());
    Verdict { failure: Some(format!("({summary}): {detail}")), ..Default::default() }
}

#[cfg(test)]
mod tests;
