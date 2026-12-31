//! `SessionStart` hook 的執行、判定與合併（REQ-309 FR-309-17；只接受 command hook）。
//!
//! 只能附加內容，不能擋下會話：`decision`、`continue` 沒有作用，exit 2 與失敗只通知使用者（同 Claude Code）。
//! 除錯紀錄不可寫出 hook 的輸出（NFR-309-02）。
use super::failure::{HookFailure, display_name};
use super::{HookOutcome, Hooks, PromptContext, non_empty, stop};
use oh_my_moda_config::settings::HookCommand;
use serde_json::{Value, json};
use std::path::Path;

const EVENT: &str = "SessionStart";
/// 還不支援的輸出欄位；回傳時警告並忽略。
const UNSUPPORTED: &[&str] = &["initialUserMessage", "reloadSkills", "sessionTitle", "watchPaths"];

/// hook 收到的內容；`Option` 沒有值時省略該欄位。
#[derive(Debug, Clone, Copy, Default)]
pub struct SessionStartInput<'a> {
    pub session_id: &'a str,
    pub cwd: &'a str,
    pub scratchpad_dir: Option<&'a Path>,
    pub transcript_path: Option<&'a Path>,
    /// `startup`、`resume`、`clear` 或 `fork`；matcher 比對這個值。
    pub source: &'a str,
    pub model: Option<&'a str>,
    pub session_title: Option<&'a str>,
}

/// 合併後的結果，依設定順序排列。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SessionStartOutcome {
    pub contexts: Vec<PromptContext>,
    pub system_messages: Vec<String>,
    pub failures: Vec<String>,
    /// 要印到 stderr 的警告。
    pub warnings: Vec<String>,
}

impl Hooks {
    /// 是否有 hook 要執行；沒有時呼叫端不必準備輸入（NFR-309-01）。
    pub fn has_session_start(&self, source: &str) -> bool {
        self.configured(EVENT) && !self.matching_hooks(EVENT, source).is_empty()
    }

    /// 執行全部符合的 hook 並合併結果。
    pub async fn run_session_start(&self, input: SessionStartInput<'_>) -> SessionStartOutcome {
        let mut merged = SessionStartOutcome::default();
        let (matched, others): (Vec<_>, Vec<_>) =
            self.matching_hooks(EVENT, input.source).into_iter().partition(|m| m.hook.kind == "command");
        for other in &others {
            let name = display_name(&other.hook);
            merged.warnings.push(format!("warning: {EVENT} hook [{name}]: this event supports only command hooks; it will not run"));
        }
        let context = payload(&input);
        // 這個事件不送心跳（FR-309-21）。
        let runs = matched.iter().map(|m| self.run_handler(EVENT, m, &context, false));
        for (matched, outcome) in matched.iter().zip(futures::future::join_all(runs).await) {
            merged.add(&matched.hook, outcome);
        }
        merged
    }
}

impl SessionStartOutcome {
    fn add(&mut self, hook: &HookCommand, outcome: HookOutcome) {
        let (stdout, failure) = match outcome {
            HookOutcome::Success { stdout } => (stdout, None),
            HookOutcome::Exited { code: code @ Some(_), stdout, stderr } => {
                (stdout, Some(HookFailure::Failed { code, stderr }))
            }
            HookOutcome::Exit2 { stderr, .. } => return self.failed(hook, HookFailure::Failed { code: Some(2), stderr }),
            HookOutcome::Exited { code: None, stderr, .. } => {
                return self.failed(hook, HookFailure::Failed { code: None, stderr });
            }
            HookOutcome::Failed { code, stderr } => return self.failed(hook, HookFailure::Failed { code, stderr }),
            HookOutcome::TimedOut(limit) => return self.failed(hook, HookFailure::TimedOut(limit)),
        };
        let Ok(Value::Object(fields)) = serde_json::from_str::<Value>(stdout.trim()) else {
            match failure {
                Some(failure) => self.failed(hook, failure),
                None => self.contexts.extend(non_empty(stdout).map(|text| PromptContext { plain: true, text })),
            }
            return;
        };
        let common = match stop::parse(EVENT, &stdout) {
            Ok(common) => common,
            Err(problem) => return self.failed(hook, failure.unwrap_or(HookFailure::InvalidOutput(problem))),
        };
        self.system_messages.extend(common.system_messages);
        let specific = fields.get("hookSpecificOutput").and_then(Value::as_object);
        for key in UNSUPPORTED.iter().filter(|key| specific.is_some_and(|s| s.contains_key(**key))) {
            let name = display_name(hook);
            self.warnings.push(format!("warning: {EVENT} hook [{name}]: {key} is not supported yet and was ignored"));
        }
        match (common.contexts.into_iter().next(), failure) {
            (Some(text), _) => self.contexts.push(PromptContext { plain: false, text }),
            (None, Some(failure)) => self.failed(hook, failure),
            (None, None) => {}
        }
    }

    /// 會話照常開始；`onFailure: "block"` 只改變訊息。
    fn failed(&mut self, hook: &HookCommand, failure: HookFailure) {
        let detail = failure.blocking_detail(hook).unwrap_or_else(|| failure.detail());
        self.failures.push(format!("{EVENT} hook failed\n{detail}"));
    }
}

fn payload(input: &SessionStartInput<'_>) -> Value {
    let mut out = json!({
        "hook_event_name": EVENT,
        "session_id": input.session_id,
        "cwd": input.cwd,
        "source": input.source,
    });
    for (key, path) in [("scratchpad_dir", input.scratchpad_dir), ("transcript_path", input.transcript_path)] {
        if let Some(path) = path {
            out[key] = json!(path.to_string_lossy());
        }
    }
    for (key, text) in [("model", input.model), ("session_title", input.session_title)] {
        if let Some(text) = text {
            out[key] = json!(text);
        }
    }
    out
}

#[cfg(test)]
mod tests;
