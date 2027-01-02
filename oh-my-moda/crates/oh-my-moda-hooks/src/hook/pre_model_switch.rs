//! `PreModelSwitch` hook 的執行、判定與合併（REQ-141）。
//!
//! 模型切換生效前觸發。`block`、`exit 2` 與逾時一律阻擋切換（逾時不論 `onFailure`）；
//! `ask` 要求確認（`-p` 與非互動路徑即阻擋）；`allow` 放行。`updatedInput` 與 `continue`
//! 對此事件不生效；`systemMessage` 顯示為通知，`additionalContext` 不進下一請求。
//! 多個 hook 以 `deny > ask > allow` 合併，與登記順序無關（NFR-141-06）。
//! 僅實作 hook 事件本身：`/model` 與 stream-json `set_model` 的觸發點由後續 PR 補齊。
use super::failure::{HookFailure, display_name};
use super::{HookOutcome, Hooks, non_empty, HookSource};
use oh_my_moda_config::printable::printable;
use oh_my_moda_config::settings::{HookCommand, HookOnFailure};
use serde_json::{Map, Value, json};
use std::time::Duration;

const EVENT: &str = "PreModelSwitch";

/// `PreModelSwitch` hook 收到的內容（CC 2.1.358 實測：Pre、Post  payload 相同）。
#[derive(Debug, Clone, Default)]
pub struct PreModelSwitchInput<'a> {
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

/// 單一 hook 的決策。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum PreModelSwitchDecision {
    #[default]
    Unset,
    Allow,
    /// 要求確認；字串為理由。`-p`／非互動路徑即阻擋。
    Ask(String),
    /// 阻擋；字串為理由。
    Block(String),
}

impl PreModelSwitchDecision {
    /// 合併時的嚴格程度：`block` ＞ `ask` ＞ `allow`。
    pub(super) fn rank(&self) -> u8 {
        match self {
            Self::Unset => 0,
            Self::Allow => 1,
            Self::Ask(_) => 2,
            Self::Block(_) => 3,
        }
    }
}

/// 合併後的結果，依設定順序留存各 hook 的訊息與失敗。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PreModelSwitchOutcome {
    pub decision: PreModelSwitchDecision,
    pub source: HookSource,
    /// 因失敗而放行時的細節（依設定順序）。
    pub failures: Vec<String>,
    /// 每個 hook 的 `systemMessage`；呼叫端以通知顯示。
    pub system_messages: Vec<String>,
    /// 每個 hook 的 `additionalContext`；此事件不送往模型。
    pub contexts: Vec<String>,
}

struct Verdict {
    decision: PreModelSwitchDecision,
    source: HookSource,
    failure: Option<String>,
    system_message: Option<String>,
    context: Option<String>,
}

impl Hooks {
    /// 是否有符合 `to_model` 的 PreModelSwitch hook；沒有時呼叫端不必準備輸入。
    pub fn has_pre_model_switch(&self, to_model: &str) -> bool {
        self.configured(EVENT) && !self.matching_hooks(EVENT, to_model).is_empty()
    }

    /// 執行全部符合的 hook 並合併結果。
    pub async fn run_pre_model_switch(&self, input: PreModelSwitchInput<'_>) -> PreModelSwitchOutcome {
        let matched = self.matching_hooks(EVENT, input.to_model);
        let context = payload(&input);
        let mut merged = PreModelSwitchOutcome::default();
        let mut best: Option<(u8, HookSource, PreModelSwitchDecision)> = None;
        for matched in &matched {
            let hook = &matched.hook;
            if hook.condition.is_some() {
                // `if` 非空：此事件下該 hook 永不執行。
                continue;
            }
            let outcome = self.run_handler(EVENT, matched, &context, self.heartbeat_enabled).await;
            let verdict = judge(hook, outcome, matched.plugin_name());
            merged.system_messages.extend(verdict.system_message);
            merged.contexts.extend(verdict.context);
            merged.failures.extend(verdict.failure);
            let rank = verdict.decision.rank();
            if best.is_none() || rank > best.as_ref().unwrap().0 {
                best = Some((rank, verdict.source, verdict.decision));
            }
        }
        if let Some((_, source, decision)) = best {
            merged.decision = decision;
            merged.source = source;
        }
        merged
    }
}

fn payload(input: &PreModelSwitchInput<'_>) -> Value {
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

fn block_reason_of(hook: &HookCommand, failure: &HookFailure) -> String {
    let command = display_name(hook);
    match failure {
        HookFailure::TimedOut(_) => format!("{EVENT} hook did not respond before its timeout"),
        _ => format!("[{command}]: {}; blocking because onFailure is \"block\"", failure.detail()),
    }
}

/// 未給決策的結果（放行，不記錄失敗）。
fn verdict_unset(source: HookSource) -> Verdict {
    Verdict { decision: PreModelSwitchDecision::Unset, source, failure: None, system_message: None, context: None }
}

/// `onFailure: "block"` 時的阻擋結果（原因來自失敗細節，顯示給使用者）。
fn verdict_block(hook: &HookCommand, source: HookSource, failure: &HookFailure) -> Verdict {
    Verdict { decision: PreModelSwitchDecision::Block(block_reason_of(hook, failure)), source, failure: None, system_message: None, context: None }
}

/// 把一個 hook 的執行結果換成決策。
fn judge(hook: &HookCommand, outcome: HookOutcome, plugin: Option<&str>) -> Verdict {
    let source = source_of(hook, plugin);
    let (decision, system_message, context, failure) = match outcome {
        HookOutcome::Success { stdout } => {
            // 空輸出視為成功（REQ-141 CC 實測：空輸出與壞 JSON／純文字皆放行，不記錄失敗）；
            // 不阻擋切換，不論 `onFailure`（與 stop.rs 的空輸出處理一致）。
            if stdout.trim().is_empty() {
                return verdict_unset(source);
            }
            match parse(&stdout) {
                Ok(decided) => {
                    // 頂層 `decision` 欄位存在但值無效（如 `"deny"`）：無法當成決策；
                    // `onFailure: "block"` 時阻擋並給原因，否則放行（FR-141-07、AC-141-06）。
                    if decided.top_decision_invalid {
                        let failure =
                            HookFailure::InvalidOutput("hook output's top-level decision is invalid".to_string());
                        return match hook.on_failure {
                            HookOnFailure::Block => verdict_block(hook, source, &failure),
                            HookOnFailure::Continue => verdict_unset(source),
                        };
                    }
                    return Verdict {
                        decision: decided.decision.unwrap_or(PreModelSwitchDecision::Unset),
                        source,
                        failure: None,
                        system_message: decided.system_message,
                        context: decided.context,
                    };
                }
                Err(_) => {
                    // 壞 JSON / 純文字：onFailure: "block" 時阻擋並記錄失敗，否則放行（FR-141-07、AC-141-06）。
                    let failure = HookFailure::InvalidOutput(
                        "hook output is not a single JSON object".to_string(),
                    );
                    return match hook.on_failure {
                        HookOnFailure::Block => verdict_block(hook, source, &failure),
                        HookOnFailure::Continue => verdict_unset(source),
                    };
                }
            }
        },
        HookOutcome::Exit2 { stderr, .. } => {
            let reason = non_empty(stderr).unwrap_or_else(|| format!("{EVENT} hook exited with code 2"));
            return Verdict { decision: PreModelSwitchDecision::Block(reason), source, failure: None, system_message: None, context: None };
        }
        HookOutcome::Exited { code, stdout, stderr } => match parse(&stdout) {
            Ok(decided) => {
                if let Some(decision) = decided.decision {
                    if decision.rank() > 0 {
                        return Verdict { decision, source, failure: None, system_message: decided.system_message, context: decided.context };
                    }
                }
                let failure = HookFailure::Failed { code, stderr };
                return match failure.blocking_detail(hook) {
                    Some(reason) => Verdict { decision: PreModelSwitchDecision::Block(reason), source, failure: None, system_message: None, context: None },
                    None => Verdict { decision: PreModelSwitchDecision::Unset, source, failure: Some(failure.detail()), system_message: None, context: None },
                };
            }
            Err(_) => {
                let failure = HookFailure::Failed { code, stderr };
                return match failure.blocking_detail(hook) {
                    Some(reason) => Verdict { decision: PreModelSwitchDecision::Block(reason), source, failure: None, system_message: None, context: None },
                    None => Verdict { decision: PreModelSwitchDecision::Unset, source, failure: Some(failure.detail()), system_message: None, context: None },
                };
            }
        },
        HookOutcome::Failed { code, stderr } => {
            let failure = HookFailure::Failed { code, stderr };
            return match failure.blocking_detail(hook) {
                Some(reason) => Verdict { decision: PreModelSwitchDecision::Block(reason), source, failure: None, system_message: None, context: None },
                None => Verdict { decision: PreModelSwitchDecision::Unset, source, failure: Some(failure.detail()), system_message: None, context: None },
            };
        }
        HookOutcome::TimedOut(limit) => {
            return Verdict { decision: PreModelSwitchDecision::Block(failure_timeout(&limit)), source, failure: None, system_message: None, context: None };
        }
    };
    Verdict { decision, source, failure, system_message, context }
}

/// 解析 hook stdout：整個輸出須為單一 JSON 物件。
/// 傳回的決策以 `decision` 為準，其次是 `hookSpecificOutput.permissionDecision`；
/// 同一 hook 內多義時取嚴格者（block ＞ deny ＞ ask ＞ allow）。
fn parse(stdout: &str) -> Result<Decided, String> {
    let Ok(Value::Object(output)) = serde_json::from_str::<Value>(stdout.trim()) else {
        return Err("output is not a single JSON object".to_string());
    };
    let mut system_message = None;
    let mut context = None;
    if let Some(text) = text_field(&output, "systemMessage") {
        system_message = Some(text);
    }
    if let Some(Value::Object(fields)) = output.get("hookSpecificOutput") {
        if let Some(text) = text_field(fields, "additionalContext") {
            context = Some(text);
        }
    }
    let (top, top_decision_invalid) = top_level(&output);
    let specific = hook_specific(&output)?;
    // 權重較高者勝出；同級保留 hookSpecificOutput 的寫法。
    let decision = match (&top, &specific) {
        (None, dec) | (dec, None) => dec.clone(),
        (Some(top), Some(specific)) if top.rank() > specific.rank() => Some(top.clone()),
        _ => specific.clone(),
    };
    Ok(Decided { decision, system_message, context, top_decision_invalid })
}

struct Decided {
    decision: Option<PreModelSwitchDecision>,
    system_message: Option<String>,
    context: Option<String>,
    /// 頂層 `decision` 欄位存在但值無效（如 `"deny"`）：整段輸出無法當成決策。
    top_decision_invalid: bool,
}

/// 頂層 `decision`：`block` 等同 `deny`，`approve` 等同 `allow`。
/// 第二個回傳值：欄位存在但值無效（如 `"deny"`），需依 `onFailure` 處理。
fn top_level(output: &Map<String, Value>) -> (Option<PreModelSwitchDecision>, bool) {
    match output.get("decision") {
        None | Some(Value::Null) => (None, false),
        Some(Value::String(d)) if d == "block" => (
            Some(PreModelSwitchDecision::Block(reason_field(output, "reason").unwrap_or_else(|| "Blocked by hook".to_string()))),
            false,
        ),
        Some(Value::String(d)) if d == "approve" => (Some(PreModelSwitchDecision::Allow), false),
        _ => (None, true), // 無效值：整段輸出視為無法解析的決策
    }
}

/// `hookSpecificOutput.permissionDecision`：`allow`／`deny`／`ask`。
fn hook_specific(output: &Map<String, Value>) -> Result<Option<PreModelSwitchDecision>, String> {
    let Some(fields) = output.get("hookSpecificOutput").and_then(Value::as_object) else {
        return Ok(None);
    };
    let decision = match fields.get("permissionDecision") {
        None => return Ok(None),
        Some(Value::String(d)) => match d.as_str() {
            "allow" => PreModelSwitchDecision::Allow,
            "deny" => PreModelSwitchDecision::Block(
                reason_field(fields, "permissionDecisionReason").unwrap_or_else(|| "denied by PreModelSwitch hook".to_string())),
            "ask" => PreModelSwitchDecision::Ask(
                reason_field(fields, "permissionDecisionReason").unwrap_or_else(|| "PreModelSwitch hook requires confirmation".to_string())),
            _ => return Err(format!("invalid hookSpecificOutput.permissionDecision {d}: expected one of \"allow\"|\"deny\"|\"ask\"")),
        },
        Some(_) => return Err("invalid hookSpecificOutput.permissionDecision: expected a string".to_string()),
    };
    Ok(Some(decision))
}

fn text_field(fields: &Map<String, Value>, key: &str) -> Option<String> {
    fields.get(key).and_then(Value::as_str).filter(|s| !s.trim().is_empty()).map(str::to_string)
}

fn reason_field(fields: &Map<String, Value>, key: &str) -> Option<String> {
    text_field(fields, key)
}

fn failure_timeout(limit: &Duration) -> String {
    format!("{EVENT} hook did not respond before its timeout ({:.0}s)", limit.as_secs_f64())
}

#[cfg(test)]
mod tests;
