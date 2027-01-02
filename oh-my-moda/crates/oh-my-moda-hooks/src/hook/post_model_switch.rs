//! `PostModelSwitch` hook 的執行、判定與合併（REQ-141）。
//!
//! 模型切換生效後觸發；其回傳不得改變已生效的切換（不得「事後 block」，失敗也不回滾）。
//! `systemMessage` 以 `PostModelSwitch:<模型> says: ...` 顯示；`hookSpecificOutput.additionalContext`
//! 進入下一請求。`decision: "block"`、`continue: false` 與逾時皆不回滾，只回報。
use super::failure::HookFailure;
use super::{HookOutcome, Hooks, HookSource, non_empty};
use oh_my_moda_config::printable::printable;
use oh_my_moda_config::settings::HookCommand;
use serde_json::{Map, Value, json};

const EVENT: &str = "PostModelSwitch";

/// `PostModelSwitch` hook 收到的內容（CC 2.1.358 實測：Pre、Post payload 相同）。
#[derive(Debug, Clone, Default)]
pub struct PostModelSwitchInput<'a> {
    pub session_id: &'a str,
    pub cwd: &'a str,
    /// 切換前的模型全名。
    pub from_model: &'a str,
    /// 切換後的模型全名；matcher 比對這個值。
    pub to_model: &'a str,
    /// 使用者輸入的原字串（例如 `sonnet`）；未給時省略。
    pub requested_model: Option<&'a str>,
    /// `command`、`sdk` 或 `resume`。
    pub source: &'a str,
    pub context_tokens: Option<u64>,
    pub prompt_cache_warm: Option<bool>,
    pub cache_ttl: Option<&'a str>,
    pub estimated_cache_write_usd: Option<f64>,
    pub pricing: Option<&'a str>,
}

/// 合併後的結果；切換本身已生效，此處只收集訊息與失敗。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PostModelSwitchOutcome {
    /// 每個 hook 的 `systemMessage`，格式為 `PostModelSwitch:<模型> says: ...`。
    pub system_messages: Vec<String>,
    /// 每個 hook 的 `additionalContext`；進入下一請求。
    pub contexts: Vec<String>,
    /// 失敗細節（不阻擋切換）。
    pub failures: Vec<String>,
}

struct Verdict {
    system_message: Option<String>,
    context: Option<String>,
    failure: Option<String>,
}

impl Hooks {
    /// 是否有符合 `to_model` 的 PostModelSwitch hook。
    pub fn has_post_model_switch(&self, to_model: &str) -> bool {
        self.configured(EVENT) && !self.matching_hooks(EVENT, to_model).is_empty()
    }

    /// 執行全部符合的 hook 並合併結果；不會因此阻擋或回滾切換。
    pub async fn run_post_model_switch(&self, input: PostModelSwitchInput<'_>) -> PostModelSwitchOutcome {
        let matched = self.matching_hooks(EVENT, input.to_model);
        let context = payload(&input);
        let mut merged = PostModelSwitchOutcome::default();
        for matched in &matched {
            let hook = &matched.hook;
            if hook.condition.is_some() {
                // `if` 非空：此事件下該 hook 永不執行。
                continue;
            }
            let outcome = self.run_handler(EVENT, matched, &context, self.heartbeat_enabled).await;
            let verdict = judge(hook, outcome, input.to_model, matched.plugin_name());
            merged.system_messages.extend(verdict.system_message);
            merged.contexts.extend(verdict.context);
            merged.failures.extend(verdict.failure);
        }
        merged
    }
}

fn payload(input: &PostModelSwitchInput<'_>) -> Value {
    let mut out = json!({
        "hook_event_name": EVENT,
        "session_id": input.session_id,
        "cwd": input.cwd,
        "from_model": input.from_model,
        "to_model": input.to_model,
        "source": input.source,
    });
    if let Some(v) = input.requested_model {
        out["requested_model"] = json!(v);
    }
    if let Some(v) = input.context_tokens {
        out["context_tokens"] = json!(v);
    }
    if let Some(v) = input.prompt_cache_warm {
        out["prompt_cache_warm"] = json!(v);
    }
    if let Some(v) = input.cache_ttl {
        out["cache_ttl"] = json!(v);
    }
    if let Some(v) = input.estimated_cache_write_usd {
        out["estimated_cache_write_usd"] = json!(v);
    }
    if let Some(v) = input.pricing {
        out["pricing"] = json!(v);
    }
    out
}

fn source_of(hook: &HookCommand, plugin: Option<&str>) -> HookSource {
    plugin.map_or(HookSource::Settings, |n| HookSource::Plugin(printable(n)))
}

/// 把一個 hook 的執行結果換成訊息；從不阻擋。
fn judge(hook: &HookCommand, outcome: HookOutcome, to_model: &str, plugin: Option<&str>) -> Verdict {
    match outcome {
        HookOutcome::Success { stdout } => match parse(&stdout) {
            Ok(decided) => Verdict {
                system_message: decided.system_message.map(|text| format!("PostModelSwitch:{to_model} says: {text}")),
                context: decided.context,
                failure: None,
            },
            Err(_) => Verdict { system_message: None, context: None, failure: None }, // 壞 JSON / 純文字：不阻擋，不記錄
        },
        HookOutcome::Exit2 { stderr, .. } => Verdict {
            system_message: None,
            context: None,
            failure: Some(non_empty(stderr).unwrap_or_else(|| format!("{EVENT} hook exited with code 2"))),
        },
        HookOutcome::Exited { code, stdout, stderr } => Verdict {
            system_message: None,
            context: None,
            failure: Some(HookFailure::Failed { code, stderr }.detail()),
        },
        HookOutcome::Failed { code, stderr } => Verdict {
            system_message: None,
            context: None,
            failure: Some(HookFailure::Failed { code, stderr }.detail()),
        },
        HookOutcome::TimedOut(limit) => Verdict {
            system_message: None,
            context: None,
            failure: Some(format!("{EVENT} hook did not respond before its timeout ({:.0}s)", limit.as_secs_f64())),
        },
    }
}

/// 解析 hook stdout：僅採用 `systemMessage` 與 `hookSpecificOutput.additionalContext`；
/// `decision`、`continue` 對此事件不生效，不視為錯誤。
fn parse(stdout: &str) -> Result<Decided, String> {
    let Ok(Value::Object(output)) = serde_json::from_str::<Value>(stdout.trim()) else {
        return Err("output is not a single JSON object".to_string());
    };
    let mut system_message = None;
    let mut context = None;
    if let Some(text) = text_field(&output, "systemMessage") {
        system_message = Some(text);
    }
    if let Some(fields) = output.get("hookSpecificOutput").and_then(Value::as_object) {
        if let Some(text) = text_field(fields, "additionalContext") {
            context = Some(text);
        }
    }
    Ok(Decided { system_message, context })
}

struct Decided {
    system_message: Option<String>,
    context: Option<String>,
}

fn text_field(fields: &Map<String, Value>, key: &str) -> Option<String> {
    fields.get(key).and_then(Value::as_str).filter(|s| !s.trim().is_empty()).map(str::to_string)
}

#[cfg(test)]
mod tests;
