//! `UserPromptExpansion` 命令展開 hook（FR-309-26；REQ-309 第二批）。
//!
//! 使用者輸入的 skill、自訂命令（slash_command）或 MCP prompt（mcp_prompt）展開前觸發；
//! `decision:"block"` 或結束碼 2 阻擋展開（不發模型請求，顯示理由與原輸入），
//! `additionalContext` 隨展開後的提示送出。內建命令與一般文字不觸發。
use super::failure::{display_name, HookFailure};
use super::{HookOutcome, HookPaths, Hooks, missing_script, non_empty, stop};
use oh_my_moda_config::settings::HookCommand;
use serde_json::{Map, Value, json};
use std::path::Path;

const EVENT: &str = "UserPromptExpansion";

/// hook 收到的內容；`Option` 沒有值時省略該欄位。
#[derive(Debug, Clone, Copy, Default)]
pub struct UserPromptExpansionInput<'a> {
    pub session_id: &'a str,
    pub cwd: &'a str,
    pub paths: HookPaths<'a>,
    /// `slash_command` 或 `mcp_prompt`。
    pub expansion_type: &'a str,
    /// 命令正式名稱。
    pub command_name: &'a str,
    /// 保留原空白的參數。
    pub command_args: &'a str,
    /// `user`/`project`/`plugin`/`builtin`。
    pub command_source: Option<&'a str>,
    /// 輸入原文。
    pub prompt: &'a str,
}

/// 合併後的結果，依設定順序排列。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UserPromptExpansionOutcome {
    /// `decision:"block"` 或結束碼 2 的理由；阻擋展開。
    pub block: Option<String>,
    /// `additionalContext`；隨展開後的提示送出。
    pub contexts: Vec<String>,
    /// 不送給模型的失敗。
    pub failures: Vec<String>,
    /// 要印到 stderr 的警告。
    pub warnings: Vec<String>,
    /// 頂層 `systemMessage` 的內容；每個 hook 各顯示一則，依設定順序。
    pub system_messages: Vec<String>,
}

impl Hooks {
    /// 是否有符合的 `UserPromptExpansion` hook；沒有時呼叫端不必準備輸入（NFR-309-01）。
    pub fn has_user_prompt_expansion(&self) -> bool {
        self.configured(EVENT) && !self.matching_hooks(EVENT, "").is_empty()
    }

    /// 執行全部 `UserPromptExpansion` hook 並合併結果；不套用 matcher。
    pub async fn run_user_prompt_expansion(&self, input: UserPromptExpansionInput<'_>) -> UserPromptExpansionOutcome {
        let matched = self.matching_hooks(EVENT, "");
        if matched.is_empty() {
            return UserPromptExpansionOutcome::default();
        }
        let context = payload(&input);
        let runs = matched.iter().map(|m| self.run_handler(EVENT, m, &context, self.heartbeat_enabled));
        let mut merged = UserPromptExpansionOutcome::default();
        for (matched, outcome) in matched.iter().zip(futures::future::join_all(runs).await) {
            let hook = &matched.hook;
            let verdict = judge(hook, outcome, matched.plugin.is_some());
            log(hook, &verdict);
            if verdict.block.is_some() && merged.block.is_none() {
                merged.block = verdict.block;
            }
            merged.contexts.extend(verdict.context);
            merged.failures.extend(verdict.failure.map(|detail| format!("{EVENT} hook failed\n{detail}")));
            merged.system_messages.extend(verdict.system_message);
            merged.warnings.extend(verdict.warning.filter(|text| stop::first_time(input.session_id, hook, text)));
        }
        merged
    }
}

fn payload(input: &UserPromptExpansionInput<'_>) -> Value {
    let mut out = json!({
        "hook_event_name": EVENT,
        "session_id": input.session_id,
        "cwd": input.cwd,
        "expansion_type": input.expansion_type,
        "command_name": input.command_name,
        "command_args": input.command_args,
        "prompt": input.prompt,
    });
    for (key, path) in [("scratchpad_dir", input.paths.scratchpad_dir), ("transcript_path", input.paths.transcript_path)] {
        if let Some(path) = path { out[key] = json!(path.to_string_lossy()); }
    }
    if let Some(source) = input.command_source { out["command_source"] = json!(source); }
    input.paths.add_to(&mut out);
    out
}

fn log(hook: &HookCommand, verdict: &Verdict) {
    oh_my_moda_config::debug::log_with("hooks", || {
        let decision = if verdict.block.is_some() { "block" } else if verdict.failure.is_some() { "failed" } else { "continue" };
        format!("{EVENT} hook {:?}: {decision}", display_name(hook))
    })
}

#[derive(Debug, Default)]
struct Verdict {
    block: Option<String>,
    context: Option<String>,
    system_message: Option<String>,
    failure: Option<String>,
    warning: Option<String>,
}

fn judge(hook: &HookCommand, outcome: HookOutcome, from_plugin: bool) -> Verdict {
    let (stdout, exit2, failure) = match outcome {
        HookOutcome::Success { stdout } => (stdout, None, None),
        HookOutcome::Exit2 { stdout, stderr } if missing_script::is_missing_script(EVENT, from_plugin, &stdout, &stderr) => {
            return failed(hook, HookFailure::Failed { code: Some(2), stderr });
        }
        HookOutcome::Exit2 { stdout, stderr } => (stdout, Some(stderr), None),
        HookOutcome::Exited { code: code @ Some(_), stdout, stderr } => (stdout, None, Some(HookFailure::Failed { code, stderr })),
        HookOutcome::Exited { code: None, stderr, .. } => return failed(hook, HookFailure::Failed { code: None, stderr }),
        HookOutcome::Failed { code, stderr } => return failed(hook, HookFailure::Failed { code, stderr }),
        HookOutcome::TimedOut(limit) => return failed(hook, HookFailure::TimedOut(limit)),
    };
    let output = match Output::parse(&stdout) {
        Ok(output) => output,
        Err(_) if exit2.is_some() => Output::default(),
        Err(problem) => return failed(hook, failure.unwrap_or(HookFailure::InvalidOutput(problem))),
    };
    let block = if output.end { Some(format!("Operation stopped by hook{}", output.stop_reason.map(|r| format!(": {r}")).unwrap_or_default())) } else if let Some(reason) = output.block { Some(reason) } else { exit2.map(|stderr| format!("[{}]: {}", display_name(hook), non_empty(stderr).unwrap_or_else(|| "No stderr output".to_string()))) };
    let context = output.context.map(|text| text).or_else(|| non_empty(stdout.to_string()).filter(|_| !output.json));
    Verdict { block, context, system_message: output.system_message, failure: None, warning: warning(hook, &stdout) }
}

/// 設了 `onFailure: "block"` 時擋下，否則只回報失敗，展開照常。
fn failed(hook: &HookCommand, failure: HookFailure) -> Verdict {
    match failure.blocking_detail(hook) {
        Some(reason) => Verdict { block: Some(reason), ..Default::default() },
        None => Verdict { failure: Some(failure.detail()), ..Default::default() },
    }
}

fn warning(hook: &HookCommand, stdout: &str) -> Option<String> {
    stop::is_mixed_block(stdout).then(|| {
        let hook = display_name(hook);
        format!("warning: {EVENT} hook [{hook}]: the output is not a single JSON object; its \"block\" decision is ignored")
    })
}

/// 解析後的 stdout。
#[derive(Debug, Default)]
struct Output {
    json: bool,
    end: bool,
    stop_reason: Option<String>,
    block: Option<String>,
    context: Option<String>,
    system_message: Option<String>,
}

impl Output {
    fn parse(stdout: &str) -> Result<Self, String> {
        let Ok(Value::Object(fields)) = serde_json::from_str::<Value>(stdout.trim()) else {
            return Ok(Self::default());
        };
        let common = stop::parse(EVENT, stdout)?;
        let end = common.end;
        let stop_reason = common.stop_reason.filter(|_| end);
        let block = if common.reasons.is_empty() { None } else { Some(stop::text(&fields, "reason")?.unwrap_or_else(|| "Blocked by hook".to_string())) };
        let empty = Map::new();
        let specific = fields.get("hookSpecificOutput").and_then(Value::as_object).unwrap_or(&empty);
        let context = stop::text(specific, "additionalContext")?;
        let system_message = stop::text(&fields, "systemMessage")?;
        Ok(Self { json: true, end, stop_reason, block, context, system_message })
    }
}

#[cfg(test)]
mod tests;
