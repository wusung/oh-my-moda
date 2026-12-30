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
use super::missing_script::is_missing_script;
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
    /// `decision.updatedPermissions` 尚未支援；每次出現都警告，不經過 `first_time`。
    updated_permissions_warning: Option<String>,
    system_message: Option<String>,
}

/// `hookSpecificOutput.decision` 的合法值（物件格式：`{"behavior": "allow"|"deny", ...}`）。
enum Decision {
    Allow {
        updated_input: Option<Value>,
        updated_permissions_warning: Option<String>,
    },
    Deny { message: String, interrupt: bool },
}

/// `parse_decision` 的輸出：決策與最外層 `systemMessage`。
struct Parsed {
    decision: Option<Decision>,
    system_message: Option<String>,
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
            log(&hook, &verdict);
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
    if let Some(detail) = verdict.failure {
        merged.failures.push(format!("{EVENT} hook failed\n{detail}"));
    }
    merged.system_messages.extend(verdict.system_message);
    if let Some(text) = verdict.warning {
        if first_time(session_id, hook, &text) {
            merged.warnings.push(text);
        }
    }
    if let Some(text) = verdict.updated_permissions_warning {
        // 每次都警告，不經過 `first_time`。
        merged.warnings.push(text);
    }
    if let Some(answer) = verdict.answer {
        merged.answer = Some(answer);
    }
}

/// 把一個 hook 的執行結果換成判定；`from_plugin` 表示來源是否為外掛。
fn judge(hook: &HookCommand, outcome: HookOutcome, from_plugin: bool) -> HookVerdict {
    match outcome {
        HookOutcome::Success { stdout } => {
            let parsed = match parse_decision(&stdout) {
                Ok(p) => p,
                Err(problem) => return failure_verdict(hook, HookFailure::InvalidOutput(problem)),
            };
            match parsed.decision {
                Some(Decision::Deny { message, interrupt }) => HookVerdict {
                    answer: Some(PermissionAnswer::Deny { message, interrupt }),
                    system_message: parsed.system_message,
                    ..Default::default()
                },
                Some(Decision::Allow { updated_input, updated_permissions_warning }) => HookVerdict {
                    answer: Some(PermissionAnswer::Allow { updated_input }),
                    system_message: parsed.system_message,
                    updated_permissions_warning,
                    ..Default::default()
                },
                None => HookVerdict {
                    system_message: parsed.system_message,
                    ..text_verdict(hook, &stdout)
                },
            }
        }
        HookOutcome::Exit2 { stdout, stderr } if is_missing_script(EVENT, from_plugin, &stdout, &stderr) => {
            return failure_verdict(hook, HookFailure::Failed { code: Some(2), stderr });
        }
        HookOutcome::Exit2 { stdout, .. } => {
            let parsed = match parse_decision(&stdout) {
                Ok(p) => p,
                Err(problem) => return failure_verdict(hook, HookFailure::InvalidOutput(problem)),
            };
            match parsed.decision {
                Some(Decision::Deny { message, interrupt }) => HookVerdict {
                    answer: Some(PermissionAnswer::Deny { message, interrupt }),
                    system_message: parsed.system_message,
                    ..Default::default()
                },
                Some(Decision::Allow { updated_input, updated_permissions_warning }) => HookVerdict {
                    answer: Some(PermissionAnswer::Allow { updated_input }),
                    system_message: parsed.system_message,
                    updated_permissions_warning,
                    ..Default::default()
                },
                None => HookVerdict {
                    system_message: parsed.system_message,
                    ..text_verdict(hook, &stdout)
                },
            }
        }
        HookOutcome::Exited { code: Some(code), stdout, stderr } => {
            let parsed = match parse_decision(&stdout) {
                Ok(p) => p,
                Err(problem) => return failure_verdict(hook, HookFailure::InvalidOutput(problem)),
            };
            match parsed.decision {
                Some(Decision::Deny { message, interrupt }) => HookVerdict {
                    answer: Some(PermissionAnswer::Deny { message, interrupt }),
                    system_message: parsed.system_message,
                    ..Default::default()
                },
                Some(Decision::Allow { updated_input, updated_permissions_warning }) => match code {
                    0 | 1 | 2 => HookVerdict {
                        answer: Some(PermissionAnswer::Allow { updated_input }),
                        system_message: parsed.system_message,
                        updated_permissions_warning,
                        ..Default::default()
                    },
                    code if hook.on_failure == HookOnFailure::Block => {
                        let message = HookFailure::Failed { code: Some(code), stderr }
                            .blocking_detail(hook)
                            .unwrap_or_else(|| "Permission denied by hook".to_string());
                        HookVerdict {
                            answer: Some(PermissionAnswer::Deny { message, interrupt: false }),
                            system_message: parsed.system_message,
                            ..Default::default()
                        }
                    }
                    code => HookVerdict {
                        answer: Some(PermissionAnswer::Allow { updated_input }),
                        system_message: parsed.system_message,
                        updated_permissions_warning,
                        ..Default::default()
                    },
                },
                None => return failure_verdict(hook, HookFailure::Failed { code: Some(code), stderr }),
            }
        }
        HookOutcome::Exited { code: None, stderr, .. } => {
            // 被訊號終止：直接算失敗，不看 stdout。
            return failure_verdict(hook, HookFailure::Failed { code: None, stderr });
        }
        HookOutcome::Failed { code, stderr } => {
            return failure_verdict(hook, HookFailure::Failed { code, stderr });
        }
        HookOutcome::TimedOut(limit) => {
            return failure_verdict(hook, HookFailure::TimedOut(limit));
        }
    }
}

/// `onFailure: "block"` 時的拒絕；訊息用 `blocking_detail`（含 stderr）。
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

/// 純文字（或非 JSON 物件）的輸出：不給決策；前後夾雜 JSON 片段且真正含有
/// `hookSpecificOutput.decision` 時警告一次。一般文字不警告。
fn text_verdict(hook: &HookCommand, stdout: &str) -> HookVerdict {
    let whole_is_json_object = serde_json::from_str::<Value>(stdout.trim())
        .map(|v| v.is_object())
        .unwrap_or(false);
    let has_decision_fragment = parse_stdout_json(stdout).is_some_and(|v| {
        v.get("hookSpecificOutput")
            .and_then(Value::as_object)
            .map(|o| o.get("decision").is_some())
            .unwrap_or(false)
    });
    let warning = (!whole_is_json_object && has_decision_fragment).then(|| {
        let name = display_name(hook);
        format!(
            "warning: {EVENT} hook [{name}]: the output is not a single JSON object; \
             its \"decision\" is ignored"
        )
    });
    HookVerdict { warning, ..Default::default() }
}

/// 只記錄判定的種類：不寫 `message` 與輸入（NFR-309-02）。
fn log(hook: &HookCommand, verdict: &HookVerdict) {
    oh_my_moda_config::debug::log_with("hooks", || {
        let decision = match &verdict.answer {
            Some(PermissionAnswer::Allow { .. }) => "allow",
            Some(PermissionAnswer::Deny { .. }) => "deny",
            None if verdict.failure.is_some() => "failed",
            None => "none",
        };
        format!("{EVENT} hook {:?}: {decision}", display_name(hook))
    });
}

/// 解析 stdout 的決策。整個 stdout 須為 JSON 物件，且 `hookSpecificOutput.hookEventName`
/// 必須是 `PermissionRequest`；否則回傳沒有決策（不失敗）。
/// `decision` 欄位須為物件，含 `behavior`（`allow`/`deny`）；型別錯誤回傳 `Err`（失敗）。
/// `systemMessage` 為最外層字串欄位；型別錯誤回傳 `Err`。
fn parse_decision(stdout: &str) -> Result<Parsed, String> {
    let Ok(Value::Object(fields)) = serde_json::from_str::<Value>(stdout.trim()) else {
        return Ok(Parsed { decision: None, system_message: None });
    };
    let system_message = match fields.get("systemMessage") {
        None | Some(Value::Null) => None,
        Some(Value::String(s)) => Some(s.clone()),
        Some(other) => return Err(format!("invalid systemMessage {other}: expected a string")),
    };
    let specific = match fields.get("hookSpecificOutput") {
        None | Some(Value::Null) => {
            return Ok(Parsed { decision: None, system_message });
        }
        Some(Value::Object(spec)) => spec,
        Some(_) => return Err("hookSpecificOutput: expected an object".to_string()),
    };
    let applies = specific.get("hookEventName").and_then(Value::as_str) == Some(EVENT);
    if !applies {
        return Ok(Parsed { decision: None, system_message });
    }
    let decision = match specific.get("decision") {
        None | Some(Value::Null) => return Ok(Parsed { decision: None, system_message }),
        Some(Value::Object(d)) => {
            let behavior = match d.get("behavior") {
                None | Some(Value::Null) => return Ok(Parsed { decision: None, system_message }),
                Some(Value::String(b)) => b.clone(),
                Some(other) => return Err(format!("invalid behavior {other}: expected a string")),
            };
            match behavior.as_str() {
                "allow" => {
                    let updated_input = match d.get("updatedInput") {
                        None | Some(Value::Null) => None,
                        Some(Value::Object(_)) => Some(d["updatedInput"].clone()),
                        Some(_) => {
                            return Err("hookSpecificOutput.decision.updatedInput: expected an object".to_string())
                        }
                    };
                    let updated_permissions_warning = d
                        .get("updatedPermissions")
                        .filter(|v| !v.is_null())
                        .map(|_| "updatedPermissions is not supported yet and was ignored".to_string());
                    Decision::Allow {
                        updated_input,
                        updated_permissions_warning,
                    }
                }
                "deny" => {
                    let message = match d.get("message") {
                        None | Some(Value::Null) => "Permission denied by hook".to_string(),
                        Some(Value::String(s)) if !s.trim().is_empty() => s.trim().to_string(),
                        Some(Value::String(_)) => "Permission denied by hook".to_string(),
                        Some(_) => {
                            return Err("hookSpecificOutput.decision.message: expected a string".to_string())
                        }
                    };
                    let interrupt = match d.get("interrupt") {
                        None | Some(Value::Null) => false,
                        Some(Value::Bool(b)) => *b,
                        Some(_) => {
                            return Err("hookSpecificOutput.decision.interrupt: expected a boolean".to_string())
                        }
                    };
                    Decision::Deny { message, interrupt }
                }
                _ => return Ok(Parsed { decision: None, system_message }),
            }
        }
        Some(_) => return Err("hookSpecificOutput.decision: expected an object".to_string()),
    };
    Ok(Parsed { decision: Some(decision), system_message })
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
