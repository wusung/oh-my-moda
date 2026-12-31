//! `PreCompact` hook 的執行、判定與合併（REQ-309 FR-309-20；command 與 HTTP hook 共用）。
//!
//! 壓縮對話之前執行：可以擋下壓縮，或以純文字 stdout 補充摘要指示。
//! `continue`、`systemMessage`、`additionalContext` 對這個事件沒有作用（同 Claude Code）。
//! 除錯紀錄不可寫出 hook 的輸入與輸出（NFR-309-02）。
use super::failure::{HookFailure, display_name};
use super::{HookOutcome, Hooks, missing_script, non_empty, stop};
use crate::PostToolSession;
use futures::future::BoxFuture;
use oh_my_moda_config::settings::HookCommand;
use serde_json::{Value, json};

const EVENT: &str = "PreCompact";
/// 每個 hook 加入摘要指示的字元上限。
const TEXT_CHARS: usize = 10_000;

#[derive(Debug, Clone, Copy)]
pub struct PreCompactInput<'a> {
    pub session: PostToolSession<'a>,
    /// `manual` 或 `auto`；matcher 比對這個值。
    pub trigger: &'a str,
    /// `/compact` 的指示；沒有時送出 `null`。
    pub custom_instructions: Option<&'a str>,
}

/// 合併後的結果，依設定順序排列。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PreCompactOutcome {
    /// 不壓縮時要顯示的完整訊息；多個 hook 擋下時取第一個。
    pub blocked: Option<String>,
    /// 要加入摘要指示的文字。
    pub instructions: Vec<String>,
    /// 不影響壓縮的失敗；由呼叫端顯示。
    pub failures: Vec<String>,
    /// 要印到 stderr 的警告。
    pub warnings: Vec<String>,
}

#[derive(Debug, Default)]
struct Verdict {
    /// `[<命令>]: <理由>`。
    blocked: Option<String>,
    text: Option<String>,
    failure: Option<String>,
    /// `block` 前後夾雜文字，因此沒有採用；每個 hook 每個會話只警告一次。
    warning: Option<String>,
}

impl Hooks {
    /// 是否有 hook 要執行；沒有時呼叫端不必準備輸入。
    pub fn has_pre_compact(&self, trigger: &str) -> bool {
        self.configured(EVENT) && !self.matching_hooks(EVENT, trigger).is_empty()
    }

    /// 執行全部符合的 hook 並合併結果。在非 async 函式內裝箱：子代理在父代理的堆疊上執行。
    pub fn run_pre_compact<'a>(&'a self, input: PreCompactInput<'a>) -> BoxFuture<'a, PreCompactOutcome> {
        Box::pin(self.pre_compact(input))
    }

    async fn pre_compact(&self, input: PreCompactInput<'_>) -> PreCompactOutcome {
        let matched = self.matching_hooks(EVENT, input.trigger);
        let context = payload(&input);
        let runs = matched.iter().map(|m| self.run_handler(EVENT, m, &context, self.heartbeat_enabled));
        let mut merged = PreCompactOutcome::default();
        for (matched, outcome) in matched.iter().zip(futures::future::join_all(runs).await) {
            let hook = &matched.hook;
            let verdict = judge(hook, outcome, matched.plugin.is_some());
            log(hook, &verdict);
            merged.add(verdict, |text| stop::first_time(input.session.session_id, hook, text));
        }
        merged
    }
}

impl PreCompactOutcome {
    fn add(&mut self, verdict: Verdict, first_time: impl FnOnce(&str) -> bool) {
        if self.blocked.is_none() {
            self.blocked = verdict.blocked.map(|reason| format!("Compaction blocked by {EVENT} hook: {reason}"));
        }
        self.instructions.extend(verdict.text.map(limit));
        self.failures.extend(verdict.failure.map(|detail| format!("{EVENT} hook failed\n{detail}")));
        self.warnings.extend(verdict.warning.filter(|text| first_time(text)));
    }
}

fn limit(text: String) -> String {
    let chars = text.chars().count();
    if chars <= TEXT_CHARS {
        return text;
    }
    let kept: String = text.chars().take(TEXT_CHARS).collect();
    format!("{kept}\n\n[{EVENT} hook output truncated: showing the first {TEXT_CHARS} of {chars} characters]")
}

fn payload(input: &PreCompactInput<'_>) -> Value {
    let session = &input.session;
    let mut out = json!({
        "hook_event_name": EVENT,
        "session_id": session.session_id,
        "cwd": session.cwd,
        "permission_mode": session.permission_mode,
        "trigger": input.trigger,
        "custom_instructions": input.custom_instructions,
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
    out
}

/// 只記錄判定的種類：理由與輸出可能引用對話內容。
fn log(hook: &HookCommand, verdict: &Verdict) {
    oh_my_moda_config::debug::log_with("hooks", || {
        let decision = match verdict {
            Verdict { blocked: Some(_), .. } => "block",
            Verdict { failure: Some(_), .. } => "failed",
            _ => "continue",
        };
        format!("{EVENT} hook {:?}: {decision}, instructions: {}", display_name(hook), verdict.text.is_some())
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
    let (json, block) = match block_reason(&stdout) {
        Ok(parsed) => parsed,
        // exit 2 一律擋下，不看 stdout 是否有效。
        Err(_) if exit2.is_some() => (true, None),
        Err(problem) => return failed(hook, failure.unwrap_or(HookFailure::InvalidOutput(problem))),
    };
    let stderr = || exit2.map(|text| non_empty(text).unwrap_or_else(|| "No stderr output".to_string()));
    if let Some(reason) = block.or_else(stderr) {
        return Verdict { blocked: Some(format!("[{}]: {reason}", display_name(hook))), ..Default::default() };
    }
    if let Some(failure) = failure {
        return failed(hook, failure);
    }
    let warning = stop::is_mixed_block(&stdout).then(|| {
        let hook = display_name(hook);
        format!("warning: {EVENT} hook [{hook}]: the output is not a single JSON object; its \"block\" decision is ignored")
    });
    Verdict { text: non_empty(stdout).filter(|_| !json), warning, ..Default::default() }
}

/// stdout 是否為 JSON 物件，以及 `decision: "block"` 的理由；`Err` 為欄位型別錯誤的原因。
fn block_reason(stdout: &str) -> Result<(bool, Option<String>), String> {
    let Ok(Value::Object(fields)) = serde_json::from_str::<Value>(stdout.trim()) else {
        return Ok((false, None));
    };
    if stop::parse(EVENT, stdout)?.reasons.is_empty() {
        return Ok((true, None));
    }
    // `stop::parse` 沒有理由時的預設文字與這個事件不同。
    Ok((true, Some(stop::text(&fields, "reason")?.unwrap_or_else(|| "Blocked by hook".to_string()))))
}

/// 設了 `onFailure: "block"` 時擋下；否則只回報失敗，照常壓縮。
fn failed(hook: &HookCommand, failure: HookFailure) -> Verdict {
    match failure.blocking_detail(hook) {
        Some(reason) => Verdict { blocked: Some(reason), ..Default::default() },
        None => Verdict { failure: Some(failure.detail()), ..Default::default() },
    }
}

#[cfg(test)]
mod tests;
