//! PreToolUse hook 輸出的決策與解析（D-196；REQ-004 FR-004-08）。
//!
//! 整個 stdout 是一個 JSON 物件時嚴格解析。`deny` 例外：保留寬鬆寫法並附上警告（OQ-1），
//! 否則目前擋得住的把關 hook 會無聲失效。
use super::failure::{HookFailure, display_name};
use super::stop::{additional_context, insert_new, text};
use super::{HookOutcome, non_empty};
use oh_my_moda_config::printable::printable;
use oh_my_moda_config::settings::HookCommand;
use serde_json::{Map, Value};
use std::fmt;
use std::sync::Mutex;

const EVENT: &str = "PreToolUse";

/// `PreToolUse` hook 的決策。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum PreToolUseDecision {
    /// 沒有決策，照一般權限流程。
    #[default]
    Unset,
    Allow,
    /// 強制詢問；字串為理由。
    Ask(String),
    /// 尚未支援（REQ-169）：呼叫端視同沒有決策。
    Defer,
    /// 擋下；字串為理由。
    Deny(String),
}

impl PreToolUseDecision {
    /// 合併時的嚴格程度。FR-004-10 的順序是 `deny`＞`defer`＞`ask`；`defer` 實作前沒有任何效果，
    /// 排在 `ask` 之前會讓另一個 hook 的 `ask` 消失，所以暫時排在它之後。SA-169 實作時對調。
    pub(super) fn rank(&self) -> u8 {
        match self {
            Self::Unset => 0,
            Self::Allow => 1,
            Self::Defer => 2,
            Self::Ask(_) => 3,
            Self::Deny(_) => 4,
        }
    }

    /// 搭配 `deny`、`defer` 的 `updatedInput` 無效（FR-004-09）。
    fn accepts_input(&self) -> bool {
        !matches!(self, Self::Defer | Self::Deny(_))
    }
}

/// hook 的來源，顯示在詢問畫面。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum HookSource {
    #[default]
    Settings,
    /// 外掛名稱；ommd 尚未執行外掛的 hook（SA-348）。
    Plugin(String),
}

impl fmt::Display for HookSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Settings => f.write_str("[settings]"),
            Self::Plugin(name) => write!(f, "[plugin:{name}]"),
        }
    }
}

/// 一個 hook 的結果。
#[derive(Debug, Default)]
pub(super) struct HookVerdict {
    pub decision: PreToolUseDecision,
    pub updated_input: Option<Value>,
    pub source: HookSource,
    /// 決策來自設了 `"onFailure": "block"` 的失敗。
    pub by_failure: bool,
    /// 不阻擋的失敗細節。
    pub failure: Option<String>,
    /// 以寬鬆方式採用 `deny` 時，不符規格的地方。
    pub loose: Option<String>,
    /// `additionalContext`（FR-004-14）：只提供資訊，不影響決策；擋下時也要送達。
    pub context: Option<String>,
    /// `{"continue": false}`：執行完（或被擋下）後結束回合（SA-346 批次 1c）。
    pub end: bool,
    /// `stopReason`；只在 `end` 時有意義。
    pub stop_reason: Option<String>,
    /// 頂層 `systemMessage`；每個 hook 各顯示一則（SA-346 批次 1c）。
    pub system_message: Option<String>,
}

impl HookVerdict {
    /// D-405：帶 `if` 的 hook 不能核准。改寫的輸入保留，照一般權限流程判定。
    pub(super) fn withhold_approval(&mut self) {
        if self.decision == PreToolUseDecision::Allow {
            self.decision = PreToolUseDecision::Unset;
        }
    }
}

/// 把一個 hook 的執行結果換成決策；`tool` 是 Claude Code 工具名稱，`plugin` 是來源外掛名稱（設定檔為 `None`）。
pub(super) fn judge(tool: &str, hook: &HookCommand, outcome: HookOutcome, plugin: Option<&str>) -> HookVerdict {
    let (mut context, mut system_message) = (None, None);
    let failure = match outcome {
        HookOutcome::Success { stdout } => match parse(&stdout) {
            Ok(verdict) => return verdict,
            Err(problem) => HookFailure::InvalidOutput(problem),
        },
        HookOutcome::Exit2 { stdout, stderr } => {
            let reason = match plugin {
                None => non_empty(stderr).unwrap_or_else(|| "denied by PreToolUse hook (exit 2)".to_string()),
                Some(name) => plugin_exit2_reason(tool, hook, &stderr, name),
            };
            let parsed = parse(&stdout).ok();
            let context = parsed.as_ref().and_then(|verdict| verdict.context.clone());
            let system_message = parsed.as_ref().and_then(|verdict| verdict.system_message.clone());
            let (end, stop_reason) = parsed.map_or((false, None), |verdict| (verdict.end, verdict.stop_reason));
            return HookVerdict { decision: PreToolUseDecision::Deny(reason), context, end, stop_reason, system_message, ..Default::default() };
        }
        // 合法的決策 JSON 照樣採用；設了 `"block"` 時一律擋下。
        HookOutcome::Exited { code, stdout, stderr } => {
            let failure = HookFailure::Failed { code, stderr };
            match parse(&stdout) {
                Ok(verdict) if code.is_some() && verdict.decides() && failure.block_reason(tool, hook).is_none() => {
                    return verdict;
                }
                Ok(verdict) => {
                    context = verdict.context.filter(|_| code.is_some());
                    // 訊息不算決策：照樣顯示，也照樣回報失敗。
                    system_message = verdict.system_message.filter(|_| code.is_some());
                    failure
                }
                Err(_) => failure,
            }
        }
        HookOutcome::Failed { code, stderr } => HookFailure::Failed { code, stderr },
        HookOutcome::TimedOut(limit) => HookFailure::TimedOut(limit),
    };
    match failure.block_reason(tool, hook) {
        Some(reason) => {
            HookVerdict { decision: PreToolUseDecision::Deny(reason), by_failure: true, context, system_message, ..Default::default() }
        }
        None => HookVerdict { failure: Some(failure.detail()), system_message, ..Default::default() },
    }
}

/// 外掛 hook 以 exit 2 擋下的理由（FR-311-15）：第一行同 `hook error` 格式，空一行後標明來源外掛。
fn plugin_exit2_reason(tool: &str, hook: &HookCommand, stderr: &str, plugin: &str) -> String {
    let detail = non_empty(stderr.to_string()).unwrap_or_else(|| "denied by PreToolUse hook (exit 2)".to_string());
    format!(
        "PreToolUse:{tool} hook error: [{}]: {detail}\n\nThis hook comes from the {} plugin.",
        display_name(hook),
        printable(plugin)
    )
}

impl HookVerdict {
    fn decides(&self) -> bool {
        self.decision != PreToolUseDecision::Unset
            || self.updated_input.is_some()
            || self.context.is_some()
            || self.end
    }
}

/// `Err` 為不合 schema 的原因（hook 失敗，REQ-145 FR-145-04）。
fn parse(stdout: &str) -> Result<HookVerdict, String> {
    if let Ok(Value::Object(output)) = serde_json::from_str(stdout.trim()) {
        return parse_object(&output);
    }
    // 純文字：只從中找 `deny`。
    if let Some(reason) = parse_pre_tool_use_deny(stdout) {
        let loose = Some("the output is not a single JSON object".to_string());
        return Ok(HookVerdict { decision: PreToolUseDecision::Deny(reason), loose, ..Default::default() });
    }
    invalid_permission_decision(stdout).map_or_else(|| Ok(HookVerdict::default()), Err)
}

/// 頂層 `continue`：`false` 要求結束回合，`stopReason` 是理由（SA-346 批次 1c）。
/// 型別錯誤視為沒有這個決策；`stopReason` 在非 `false` 時不生效。
fn continue_decision(output: &Map<String, Value>) -> (bool, Option<String>) {
    let end = match output.get("continue") {
        None | Some(Value::Null) => false,
        Some(Value::Bool(go_on)) => !go_on,
        Some(_) => false,
    };
    let stop_reason = output
        .get("stopReason")
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty())
        .map(str::to_string)
        .filter(|_| end);
    (end, stop_reason)
}

fn parse_object(output: &Map<String, Value>) -> Result<HookVerdict, String> {
    let (end, stop_reason) = continue_decision(output);
    let system_message = text(output, "systemMessage");
    let top = top_level(output);
    let specific = match output.get("hookSpecificOutput") {
        None | Some(Value::Null) => Ok(HookVerdict::default()),
        Some(Value::Object(fields)) => hook_specific(fields),
        Some(_) => Err("hookSpecificOutput: expected an object".to_string()),
    };
    // 有效的 deny 不因另一種寫法有誤而變成放行。
    let deny = |verdict: &HookVerdict| matches!(verdict.decision, PreToolUseDecision::Deny(_));
    match (top, specific) {
        (_, Ok(mut verdict)) if deny(&verdict) => {
            verdict.end = end;
            verdict.stop_reason = stop_reason;
            verdict.system_message = system_message.ok().flatten();
            Ok(verdict)
        }
        (Ok(decision @ PreToolUseDecision::Deny(_)), specific) => {
            let context = specific.ok().and_then(|verdict| verdict.context);
            let system_message = system_message.ok().flatten();
            Ok(HookVerdict { decision, context, end, stop_reason, system_message, ..Default::default() })
        }
        (Ok(top), Ok(mut verdict)) => {
            if top.rank() > verdict.decision.rank() {
                verdict.decision = top;
            }
            verdict.end = end;
            verdict.stop_reason = stop_reason;
            verdict.system_message = system_message?;
            Ok(verdict)
        }
        (Err(problem), _) | (_, Err(problem)) => Err(problem),
    }
}

/// 頂層 `decision`：`block` 等同 `deny`，`approve` 等同 `allow`。
fn top_level(output: &Map<String, Value>) -> Result<PreToolUseDecision, String> {
    match output.get("decision") {
        None | Some(Value::Null) => Ok(PreToolUseDecision::Unset),
        Some(Value::String(d)) if d == "block" => {
            Ok(PreToolUseDecision::Deny(reason(output, "reason").unwrap_or_else(|| "Blocked by hook".to_string())))
        }
        Some(Value::String(d)) if d == "approve" => Ok(PreToolUseDecision::Allow),
        Some(other) => Err(format!("invalid decision {other}: expected one of \"approve\"|\"block\"")),
    }
}

fn hook_specific(fields: &Map<String, Value>) -> Result<HookVerdict, String> {
    let why = reason(fields, "permissionDecisionReason");
    let (note, mut loose) = (why.clone(), None);
    let decision = match fields.get("permissionDecision") {
        None => PreToolUseDecision::Unset,
        Some(value) => match value.as_str().unwrap_or_default() {
            "allow" => PreToolUseDecision::Allow,
            "ask" => PreToolUseDecision::Ask(why.unwrap_or_else(|| "PreToolUse hook requires confirmation".to_string())),
            "defer" => PreToolUseDecision::Defer,
            d if d.eq_ignore_ascii_case("deny") => {
                loose = (d != "deny").then(|| format!("permissionDecision is \"{d}\" instead of \"deny\""));
                PreToolUseDecision::Deny(why.unwrap_or_else(default_deny))
            }
            _ => return Err(invalid_decision(value)),
        },
    };
    if let (PreToolUseDecision::Allow | PreToolUseDecision::Defer, Some(why)) = (&decision, &note) {
        // FR-169-11：放行與延後的理由只寫入 debug log。
        oh_my_moda_config::debug::log_with("hooks", || format!("PreToolUse {decision:?} reason: {why}"));
    }
    let updated_input = fields.get("updatedInput").filter(|_| decision.accepts_input());
    if (decision != PreToolUseDecision::Unset || updated_input.is_some())
        && fields.get("hookEventName").and_then(Value::as_str) != Some(EVENT)
    {
        let problem = format!("hookSpecificOutput.hookEventName is not \"{EVENT}\"");
        if !matches!(decision, PreToolUseDecision::Deny(_)) {
            return Err(problem);
        }
        loose = loose.or(Some(problem));
    }
    if updated_input.is_some_and(|input| !input.is_object()) {
        return Err("hookSpecificOutput.updatedInput: expected an object".to_string());
    }
    let context = match additional_context(EVENT, fields) {
        Ok(context) => context,
        // 有效的 deny 不因內容的型別錯誤而變成放行。
        Err(_) if matches!(decision, PreToolUseDecision::Deny(_)) => None,
        Err(problem) => return Err(problem),
    };
    Ok(HookVerdict { decision, updated_input: updated_input.cloned(), loose, context, ..Default::default() })
}

fn reason(fields: &Map<String, Value>, key: &str) -> Option<String> {
    fields.get(key).and_then(Value::as_str).filter(|s| !s.trim().is_empty()).map(str::to_string)
}

fn default_deny() -> String {
    "denied by PreToolUse hook".to_string()
}

/// Extract the first JSON value from hook stdout: the whole trimmed output if
/// it parses, otherwise the span from the first `{` to the last `}`.
pub(super) fn parse_stdout_json(stdout: &str) -> Option<Value> {
    let trimmed = stdout.trim();
    if let Ok(v) = serde_json::from_str::<Value>(trimmed) {
        return Some(v);
    }
    let (start, end) = (trimmed.find('{')?, trimmed.rfind('}')?);
    serde_json::from_str(trimmed.get(start..=end)?).ok()
}

/// `permissionDecision == "deny"` inside `hookSpecificOutput` → reason.
pub(crate) fn parse_pre_tool_use_deny(stdout: &str) -> Option<String> {
    let v = parse_stdout_json(stdout)?;
    let specific = v.get("hookSpecificOutput")?.as_object()?;
    let decision = specific.get("permissionDecision")?.as_str()?;
    decision
        .eq_ignore_ascii_case("deny")
        .then(|| reason(specific, "permissionDecisionReason").unwrap_or_else(default_deny))
}

/// A `permissionDecision` outside `allow|deny|ask|defer` → failure detail
/// (FR-145-02: JSON that violates the event schema is a hook failure).
pub(crate) fn invalid_permission_decision(stdout: &str) -> Option<String> {
    let v = parse_stdout_json(stdout)?;
    let decision = v.get("hookSpecificOutput")?.get("permissionDecision")?;
    let valid = decision
        .as_str()
        .is_some_and(|d| ["allow", "deny", "ask", "defer"].iter().any(|k| d.eq_ignore_ascii_case(k)));
    (!valid).then(|| invalid_decision(decision))
}

fn invalid_decision(decision: &Value) -> String {
    format!("invalid hookSpecificOutput.permissionDecision {decision}: expected one of \"allow\"|\"deny\"|\"ask\"|\"defer\"")
}

/// 寬鬆採用 `deny` 的警告；每個 hook 每個會話只回傳一次（OQ-1）。
pub(super) fn loose_warning(session_id: &str, hook: &HookCommand, problem: &str) -> Option<String> {
    static WARNED: Mutex<Option<Vec<(String, HookCommand)>>> = Mutex::new(None);
    let mut warned = WARNED.lock().unwrap_or_else(|e| e.into_inner());
    let first = insert_new(warned.get_or_insert_with(Vec::new), (session_id.to_string(), hook.clone()));
    first.then(|| {
        format!(
            "warning: PreToolUse hook [{}]: {problem}; the call is denied, but Claude Code would ignore this deny",
            display_name(hook)
        )
    })
}

#[cfg(test)]
mod tests;
