//! `UserPromptSubmit` hook 的執行、判定與合併（SA-346 第 2 批；REQ-309；command 與 HTTP hook 共用）。
//!
//! 使用者的訊息送給模型之前執行：可以擋下或停止，或附加內容。符合的 hook 並行執行，全部完成後依設定順序合併。
//! 除錯紀錄不可寫出 `prompt` 或 hook 的輸入（NFR-309-02）。
use super::failure::{HookFailure, display_name};
use super::{HookOutcome, Hooks, missing_script, non_empty, stop};
use oh_my_moda_config::settings::HookCommand;
use serde_json::{Map, Value, json};
use std::path::Path;

const EVENT: &str = "UserPromptSubmit";

/// hook 收到的內容；`Option` 沒有值時省略該欄位。
#[derive(Debug, Clone, Copy, Default)]
pub struct UserPromptInput<'a> {
    pub session_id: &'a str,
    pub cwd: &'a str,
    pub permission_mode: &'a str,
    pub scratchpad_dir: Option<&'a Path>,
    /// 會話紀錄檔；沒有存檔時不提供。
    pub transcript_path: Option<&'a Path>,
    pub session_title: Option<&'a str>,
    pub prompt: &'a str,
}

/// 要送給模型的內容；`plain` 為純文字 stdout，否則為 `additionalContext`。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PromptContext {
    pub plain: bool,
    pub text: String,
}

/// 合併後的結果，依設定順序排列。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UserPromptOutcome {
    /// 不送出時要顯示的完整訊息。
    pub refusal: Option<String>,
    /// 訊息可以放回輸入列（只有擋下，而且沒有隱藏原文）。
    pub restore: bool,
    pub contexts: Vec<PromptContext>,
    pub system_messages: Vec<String>,
    /// 不影響送出的失敗；由呼叫端顯示。
    pub failures: Vec<String>,
    /// 要印到 stderr 的警告。
    pub warnings: Vec<String>,
    pub title: Option<String>,
}

/// 一個 hook 不讓訊息送出的方式。
#[derive(Debug, PartialEq, Eq)]
enum Refusal {
    /// `continue: false`，內容為 `stopReason`。
    Stop(Option<String>),
    Block { reason: String, show_prompt: bool },
}

#[derive(Debug, Default)]
struct Verdict {
    refusal: Option<Refusal>,
    context: Option<PromptContext>,
    system_message: Option<String>,
    failure: Option<String>,
    title: Option<String>,
    /// `block` 前後夾雜文字，因此沒有採用；每個 hook 每個會話只警告一次。
    warning: Option<String>,
}

impl Hooks {
    /// 是否有 hook 要執行；沒有時呼叫端不必準備輸入（NFR-309-01）。
    pub fn has_user_prompt(&self) -> bool {
        let configured = self.settings.hooks.hooks.contains_key(EVENT)
            || self.plugins.iter().any(|p| p.groups.iter().any(|(event, _)| event == EVENT));
        configured && !self.matching_hooks(EVENT, "").is_empty()
    }

    /// 執行全部 hook 並合併結果；不套用 matcher。
    pub async fn run_user_prompt(&self, input: UserPromptInput<'_>) -> UserPromptOutcome {
        let matched = self.matching_hooks(EVENT, "");
        if matched.is_empty() {
            return UserPromptOutcome::default();
        }
        let context = payload(input);
        let runs = matched.iter().map(|m| self.run_handler(EVENT, m, &context, self.heartbeat_enabled));
        let mut merged = UserPromptOutcome::default();
        for (matched, outcome) in matched.iter().zip(futures::future::join_all(runs).await) {
            let hook = &matched.hook;
            let verdict = judge(hook, outcome, matched.plugin.is_some());
            log(hook, &verdict);
            merged.add(verdict, input.prompt, |text| stop::first_time(input.session_id, hook, text));
        }
        if merged.refusal.is_some() {
            merged.contexts.clear();
            merged.title = None;
        }
        merged
    }
}

impl UserPromptOutcome {
    /// 加入下一個 hook 的結果；`first_time` 決定警告是否要顯示。
    fn add(&mut self, verdict: Verdict, prompt: &str, first_time: impl FnOnce(&str) -> bool) {
        let mut system_message = verdict.system_message;
        if let Some(refusal) = verdict.refusal.filter(|_| self.refusal.is_none()) {
            self.restore = matches!(refusal, Refusal::Block { show_prompt: true, .. });
            self.refusal = Some(refusal.message(system_message.take(), prompt));
        }
        self.system_messages.extend(system_message);
        self.contexts.extend(verdict.context);
        self.failures.extend(verdict.failure.map(|detail| format!("{EVENT} hook failed\n{detail}")));
        self.warnings.extend(verdict.warning.filter(|text| first_time(text)));
        // 多個 hook 都設定標題時，最後一個生效。
        self.title = verdict.title.or(self.title.take());
    }
}

impl Refusal {
    /// 顯示給使用者的完整訊息；文字同 Claude Code。
    fn message(self, system_message: Option<String>, prompt: &str) -> String {
        let (mut text, prompt) = match self {
            Self::Stop(Some(reason)) => (format!("Operation stopped by hook: {reason}"), None),
            Self::Stop(None) => ("Operation stopped by hook".to_string(), None),
            Self::Block { reason, show_prompt } => {
                (format!("{EVENT} operation blocked by hook:\n{reason}"), show_prompt.then_some(prompt))
            }
        };
        if let Some(message) = system_message {
            text.push_str(&format!("\n\n{message}"));
        }
        if let Some(prompt) = prompt {
            text.push_str(&format!("\n\nOriginal prompt: {prompt}"));
        }
        text
    }
}

fn payload(input: UserPromptInput<'_>) -> Value {
    let mut out = json!({
        "hook_event_name": EVENT,
        "session_id": input.session_id,
        "cwd": input.cwd,
        "permission_mode": input.permission_mode,
        "prompt": input.prompt,
    });
    for (key, path) in [("scratchpad_dir", input.scratchpad_dir), ("transcript_path", input.transcript_path)] {
        if let Some(path) = path {
            out[key] = json!(path.to_string_lossy());
        }
    }
    if let Some(title) = input.session_title {
        out["session_title"] = json!(title);
    }
    out
}

/// 只記錄判定的種類：理由與附加內容可能引用使用者的訊息。
fn log(hook: &HookCommand, verdict: &Verdict) {
    oh_my_moda_config::debug::log_with("hooks", || {
        let decision = match &verdict.refusal {
            Some(Refusal::Stop(_)) => "stop",
            Some(Refusal::Block { .. }) => "block",
            None if verdict.failure.is_some() => "failed",
            None => "continue",
        };
        format!("{EVENT} hook {:?}: {decision}, context: {}", display_name(hook), verdict.context.is_some())
    });
}

fn judge(hook: &HookCommand, outcome: HookOutcome, from_plugin: bool) -> Verdict {
    let (stdout, exit2, failure) = match outcome {
        HookOutcome::Success { stdout } => (stdout, None, None),
        HookOutcome::Exit2 { stdout, stderr } if missing_script::is_missing_script(EVENT, from_plugin, &stdout, &stderr) => {
            return failed(hook, HookFailure::Failed { code: Some(2), stderr });
        }
        HookOutcome::Exit2 { stdout, stderr } => (stdout, Some(stderr), None),
        HookOutcome::Exited { code: code @ Some(_), stdout, stderr } => {
            (stdout, None, Some(HookFailure::Failed { code, stderr }))
        }
        HookOutcome::Exited { code: None, stderr, .. } => return failed(hook, HookFailure::Failed { code: None, stderr }),
        HookOutcome::Failed { code, stderr } => return failed(hook, HookFailure::Failed { code, stderr }),
        HookOutcome::TimedOut(limit) => return failed(hook, HookFailure::TimedOut(limit)),
    };
    let output = match Output::parse(&stdout) {
        Ok(output) => output,
        // exit 2 一律擋下，不看 stdout 是否有效。
        Err(_) if exit2.is_some() => Output::default(),
        Err(problem) => return failed(hook, failure.unwrap_or(HookFailure::InvalidOutput(problem))),
    };
    let Output { json, end, stop_reason, block, show_prompt, context, system_message, title } = output;
    let refusal = if end {
        Some(Refusal::Stop(stop_reason))
    } else if let Some(reason) = block {
        Some(Refusal::Block { reason, show_prompt })
    } else {
        exit2.map(|stderr| {
            let detail = non_empty(stderr).unwrap_or_else(|| "No stderr output".to_string());
            Refusal::Block { reason: format!("[{}]: {detail}", display_name(hook)), show_prompt }
        })
    };
    if refusal.is_some() {
        return Verdict { refusal, system_message, ..Default::default() };
    }
    if let Some(failure) = failure {
        if context.is_none() || failure.blocking_detail(hook).is_some() {
            return Verdict { system_message, ..failed(hook, failure) };
        }
    }
    let plain = || non_empty(stdout.clone()).filter(|_| !json).map(|text| PromptContext { plain: true, text });
    let context = context.map(|text| PromptContext { plain: false, text }).or_else(plain);
    Verdict { context, system_message, title, warning: warning(hook, &stdout), ..Default::default() }
}

/// 設了 `onFailure: "block"` 時擋下，不顯示原文；否則只回報失敗，訊息照常送出。
fn failed(hook: &HookCommand, failure: HookFailure) -> Verdict {
    match failure.blocking_detail(hook) {
        Some(reason) => Verdict { refusal: Some(Refusal::Block { reason, show_prompt: false }), ..Default::default() },
        None => Verdict { failure: Some(failure.detail()), ..Default::default() },
    }
}

fn warning(hook: &HookCommand, stdout: &str) -> Option<String> {
    stop::is_mixed_block(stdout).then(|| {
        let hook = display_name(hook);
        format!("warning: {EVENT} hook [{hook}]: the output is not a single JSON object; its \"block\" decision is ignored")
    })
}

/// 解析後的 stdout；不是 JSON 物件時 `json` 為 `false`，其餘為預設值。
#[derive(Debug)]
struct Output {
    json: bool,
    end: bool,
    stop_reason: Option<String>,
    /// `decision: "block"` 的理由。
    block: Option<String>,
    show_prompt: bool,
    context: Option<String>,
    system_message: Option<String>,
    title: Option<String>,
}

impl Default for Output {
    fn default() -> Self {
        Self {
            json: false,
            end: false,
            stop_reason: None,
            block: None,
            show_prompt: true,
            context: None,
            system_message: None,
            title: None,
        }
    }
}

impl Output {
    /// `Err` 為欄位型別錯誤的原因，整份輸出無效。
    fn parse(stdout: &str) -> Result<Self, String> {
        let Ok(Value::Object(fields)) = serde_json::from_str::<Value>(stdout.trim()) else {
            return Ok(Self::default());
        };
        let common = stop::parse(EVENT, stdout)?;
        let block = match common.reasons.is_empty() {
            true => None,
            // `stop::parse` 沒有理由時的預設文字與這個事件不同。
            false => Some(stop::text(&fields, "reason")?.unwrap_or_else(|| "Blocked by hook".to_string())),
        };
        // 這兩個欄位放在頂層時不採用（同 Claude Code）。
        let empty = Map::new();
        let specific = fields.get("hookSpecificOutput").and_then(Value::as_object).unwrap_or(&empty);
        let title = stop::text(specific, "sessionTitle")?;
        let suppress = match specific.get("suppressOriginalPrompt") {
            None | Some(Value::Null) => false,
            Some(Value::Bool(suppress)) => *suppress,
            Some(other) => return Err(format!("invalid suppressOriginalPrompt {other}: expected a boolean")),
        };
        let applies = specific.get("hookEventName").and_then(Value::as_str) == Some(EVENT);
        Ok(Self {
            json: true,
            end: common.end,
            stop_reason: common.stop_reason,
            block,
            show_prompt: !(applies && suppress),
            context: common.contexts.into_iter().next(),
            system_message: common.system_messages.into_iter().next(),
            title: title.filter(|_| applies),
        })
    }
}

#[cfg(test)]
mod tests;
