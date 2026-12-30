//! `PermissionRequest` hook 的執行、判定與合併（SA-346 第 1 批；REQ-309 FR-309-13、14、16）。
//!
//! 權限判定結果為「詢問」時觸發，包含 `-p` 因無人回答而即將拒絕的情況。
//! 符合的 hook 並行執行；一收到 `deny` 就立即拒絕，其餘 hook 被丟棄（由 `process_tree`
//! 終止子行程）。沒有 `deny` 時等全部完成，有 `allow` 就核准；多個 `updatedInput`
//! 採用設定順序的最後一個。
//! 除錯紀錄只寫判定種類，不寫 `message` 與輸入（NFR-309-02）。

use crate::PostToolSession;
use super::decision::parse_stdout_json;
use super::failure::{display_name, HookFailure};
use super::stop::first_time;
use super::{HookOutcome, Hooks, tool_input};
use oh_my_moda_config::settings::{HookCommand, HookOnFailure};
use serde_json::{Value, json};
use std::path::Path;
use futures::stream::{FuturesUnordered, StreamExt};

const EVENT: &str = "PermissionRequest";

/// hook 收到的內容；與 `post_tool.rs` 的 payload 相同，但沒有 `tool_use_id`、`duration_ms`。
#[derive(Debug, Clone, Copy, Default)]
pub struct PermissionRequestInput<'a> {
    pub tool: &'a str,
    pub input: &'a Value,
}

/// hook 的決策。
#[derive(Debug, Clone, PartialEq)]
pub enum PermissionAnswer {
    Allow { updated_input: Option<Value> },
    Deny { message: String, interrupt: bool },
}

/// 一組 hook 執行完的合併結果。
#[derive(Debug, Default)]
pub struct PermissionRequestOutcome {
    /// `None`：沒有決策。
    pub answer: Option<PermissionAnswer>,
    pub failures: Vec<String>,
    pub warnings: Vec<String>,
    pub system_messages: Vec<String>,
}

/// 一個 hook 的單一判定。
#[derive(Debug, Default)]
struct HookVerdict {
    answer: Option<PermissionAnswer>,
    failure: Option<String>,
    /// `block` 前後夾雜文字，未採用；每個 hook 每個會話警告一次。
    warning: Option<String>,
    system_message: Option<String>,
}

/// `hookSpecificOutput.decision` 的合法值。
enum Decision {
    Allow { updated_input: Option<Value> },
    Deny { message: String, interrupt: bool },
}

impl Hooks {
    /// 是否有符合 `tool` 的 PermissionRequest hook 要執行。
    pub fn has_permission_request(&self, tool: &str) -> bool {
        let configured = self.settings.hooks.hooks.contains_key(EVENT)
            || self.plugins.iter().any(|p| p.groups.iter().any(|(event, _)| event == EVENT));
        configured && !self.matching_hooks(EVENT, tool).is_empty()
    }

    /// 執行全部符合的 hook 並合併；一收到 `deny` 就立即拒絕。
    pub async fn run_permission_request(
        &self,
        session: PostToolSession<'_>,
        call: PermissionRequestInput<'_>,
    ) -> PermissionRequestOutcome {
        let matched = self.matching_hooks(EVENT, call.tool);
        if matched.is_empty() {
            return PermissionRequestOutcome::default();
        }
        let context = payload(&session, call);
        let mut futures: FuturesUnordered<_> = FuturesUnordered::new();
        for (index, m) in matched.into_iter().enumerate() {
            let context = context.clone();
            futures.push(async move {
                let outcome = self.run_handler(EVENT, &m, &context, self.heartbeat_enabled).await;
                (index, m.hook.clone(), outcome, m.plugin.is_some())
            });
        }
        let mut merged = PermissionRequestOutcome::default();
        let mut collected: Vec<(usize, HookCommand, HookVerdict)> = Vec::new();
        while let Some((index, hook, outcome, from_plugin)) = futures.next().await {
            let verdict = judge(&hook, outcome, from_plugin);
            if matches!(&verdict.answer, Some(PermissionAnswer::Deny { .. })) {
                // `deny` 優先：立即拒絕，其餘 hook 被丟棄（process_tree 終止子行程）。
                drop(futures);
                merge_verdict(&mut merged, &session.session_id, &hook, verdict);
                return merged;
            }
            collected.push((index, hook, verdict));
        }
        drop(futures);
        collected.sort_by_key(|(index, _, _)| *index);
        for (_, hook, verdict) in collected {
            merge_verdict(&mut merged, &session.session_id, &hook, verdict);
        }
        merged
    }
}

/// 依設定順序合併一個 hook 的判定；`allow` 覆蓋前面的 `allow`（最後一個生效）。
fn merge_verdict(
    merged: &mut PermissionRequestOutcome,
    session_id: &str,
    hook: &HookCommand,
    verdict: HookVerdict,
) {
    merged.failures.extend(verdict.failure);
    merged.system_messages.extend(verdict.system_message);
    if let Some(text) = verdict.warning {
        if first_time(session_id, hook, &text) {
            merged.warnings.push(text);
        }
    }
    if let Some(answer) = verdict.answer {
        merged.answer = Some(answer);
    }
}

/// 把一個 hook 的執行結果換成判定；`from_plugin` 表示來源是否為外掛。
fn judge(hook: &HookCommand, outcome: HookOutcome, from_plugin: bool) -> HookVerdict {
    let _ = from_plugin;
    let (stdout, code) = match outcome {
        HookOutcome::Success { stdout } => (stdout, Some(0)),
        HookOutcome::Exit2 { stdout, .. } => (stdout, Some(2)),
        HookOutcome::Exited { code, stdout, .. } => (stdout, code),
        HookOutcome::Failed { code, stderr } => {
            return failure_verdict(hook, HookFailure::Failed { code, stderr });
        }
        HookOutcome::TimedOut(limit) => {
            return failure_verdict(hook, HookFailure::TimedOut(limit));
        }
    };
    match parse_decision(&stdout) {
        Ok(Some(decision)) => match decision {
            Decision::Deny { message, interrupt } => HookVerdict {
                answer: Some(PermissionAnswer::Deny { message, interrupt }),
                ..Default::default()
            },
            Decision::Allow { updated_input } => match code {
                Some(0) | Some(1) | Some(2) => HookVerdict {
                    answer: Some(PermissionAnswer::Allow { updated_input }),
                    ..Default::default()
                },
                Some(_) if hook.on_failure == HookOnFailure::Block => {
                    failure_verdict_block(hook, HookFailure::Failed { code, stderr: String::new() })
                }
                _ => HookVerdict {
                    answer: Some(PermissionAnswer::Allow { updated_input }),
                    ..Default::default()
                },
            },
        },
        Ok(None) => match code {
            Some(0) | Some(2) => HookVerdict::default(),
            _ => failure_verdict(hook, HookFailure::Failed { code, stderr: String::new() }),
        },
        Err(problem) => failure_verdict(hook, HookFailure::InvalidOutput(problem)),
    }
}

/// `onFailure: "block"` 時的拒絕；訊息用 `blocking_detail`。
fn failure_verdict_block(hook: &HookCommand, failure: HookFailure) -> HookVerdict {
    let message = failure
        .blocking_detail(hook)
        .unwrap_or_else(|| "Permission denied by hook".to_string());
    HookVerdict {
        answer: Some(PermissionAnswer::Deny { message, interrupt: false }),
        ..Default::default()
    }
}

/// 非 `block` 的失敗：記入 `failures`，不給決策。
fn failure_verdict(hook: &HookCommand, failure: HookFailure) -> HookVerdict {
    if hook.on_failure == HookOnFailure::Block {
        failure_verdict_block(hook, failure)
    } else {
        HookVerdict {
            failure: Some(failure.detail()),
            ..Default::default()
        }
    }
}

/// 純文字（或非 JSON 物件）的輸出：不給決策；前後夾雜 JSON 片段時警告一次。
fn text_verdict(hook: &HookCommand, stdout: &str) -> HookVerdict {
    let whole_is_json_object = serde_json::from_str::<Value>(stdout.trim())
        .map(|v| v.is_object())
        .unwrap_or(false);
    let has_json_fragment = parse_stdout_json(stdout).is_some();
    let warning = (!whole_is_json_object && has_json_fragment).then(|| {
        let name = display_name(hook);
        format!(
            "warning: {EVENT} hook [{name}]: the output is not a single JSON object; \
             its \"decision\" is ignored"
        )
    });
    HookVerdict { warning, ..Default::default() }
}

/// 解析 stdout 的決策。整個 stdout 須為 JSON 物件，且 `hookSpecificOutput.hookEventName`
/// 必須是 `PermissionRequest`；否則回傳 `Ok(None)`（無決策，不失敗）。
/// 欄位型別錯誤回傳 `Err`（失敗）。
fn parse_decision(stdout: &str) -> Result<Option<Decision>, String> {
    let Ok(Value::Object(fields)) = serde_json::from_str::<Value>(stdout.trim()) else {
        return Ok(None);
    };
    let specific = match fields.get("hookSpecificOutput") {
        None | Some(Value::Null) => return Ok(None),
        Some(Value::Object(spec)) => spec,
        Some(_) => return Err("hookSpecificOutput: expected an object".to_string()),
    };
    let applies = specific.get("hookEventName").and_then(Value::as_str) == Some(EVENT);
    if !applies {
        return Ok(None);
    }
    let decision = match specific.get("decision").and_then(Value::as_str) {
        Some("allow") => {
            let updated_input = match specific.get("updatedInput") {
                None | Some(Value::Null) => None,
                Some(Value::Object(_)) => Some(specific["updatedInput"].clone()),
                Some(_) => return Err("hookSpecificOutput.updatedInput: expected an object".to_string()),
            };
            Decision::Allow { updated_input }
        }
        Some("deny") => {
            let message = match specific.get("message") {
                None | Some(Value::Null) => "Permission denied by hook".to_string(),
                Some(Value::String(s)) if !s.trim().is_empty() => s.trim().to_string(),
                Some(Value::String(_)) => "Permission denied by hook".to_string(),
                Some(_) => return Err("hookSpecificOutput.message: expected a string".to_string()),
            };
            let interrupt = match specific.get("interrupt") {
                None | Some(Value::Null) => false,
                Some(Value::Bool(b)) => *b,
                Some(_) => return Err("hookSpecificOutput.interrupt: expected a boolean".to_string()),
            };
            Decision::Deny { message, interrupt }
        }
        _ => return Ok(None),
    };
    Ok(Some(decision))
}

/// 組成 hook 的輸入 JSON；與 `post_tool.rs` 的 payload 相同，但沒有 `tool_use_id`、`duration_ms`。
fn payload(session: &PostToolSession<'_>, call: PermissionRequestInput<'_>) -> Value {
    let mut out = json!({
        "hook_event_name": EVENT,
        "tool_name": call.tool,
        "tool_input": tool_input::to_claude_input(call.tool, call.input, Path::new(session.cwd)),
        "session_id": session.session_id,
        "cwd": session.cwd,
        "permission_mode": session.permission_mode,
    });
    if let Some(dir) = session.scratchpad_dir {
        out["scratchpad_dir"] = json!(dir.to_string_lossy());
    }
    if let Some(path) = session.transcript_path {
        out["transcript_path"] = json!(path.to_string_lossy());
    }
    out
}

#[cfg(test)]
mod tests;
