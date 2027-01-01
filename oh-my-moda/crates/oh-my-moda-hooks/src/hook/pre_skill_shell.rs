//! `PreSkillShellCommand` hook 事件（REQ-113 FR-113-01～08）。
//!
//! 技能或自訂命令的內嵌 shell 指令（`` !`命令` `` 與 ` ```! ` 區塊）在載入、執行前觸發；
//! 每條指令各觸發一次，hook 可拒絕該指令，技能本體照常載入。相較於 Claude Code 的實測，
//! 見 `docs/architecture/SA-122/cc-2.1.358.txt`。
//!
//! # Payload 欄位（stdin JSON）
//! 共用欄位（session_id、cwd、transcript_path、scratchpad_dir、permission_mode）外有
//! `tool_name:"Bash"`、`tool_input.command`、`tool_use_id`、`command_name`、`command_source`、`invoked_by`;
//! 子代理另有 `agent_id`、`agent_type`；沒有檔案路徑與行號欄位（FR-113-02、NFR-113-02）。
//!
//! # 決策協定（FR-113-03～05）
//! exit 2、`permissionDecision` 為 deny／ask／defer、`decision:"block"`、回了 `updatedInput`、
//! `hookEventName` 不是本事件、prompt／agent 型 hook → 跳過該指令，代入 `[not run: blocked by hook: <理由>]`；
//! 技能繼續載入，其他指令不受影響。`allow`、`approve`、無輸出 → 照常執行；hook 只能拒絕，不能取代權限核准。
//! exit 1、逾時、純文字、壞 JSON、hook 程式不存在 → 指令照常執行（fail-open）；只有設 `onFailure:"block"` 時拒絕。
//! `{"continue": false}` → 停止整個回合。

use std::time::Instant;

use oh_my_moda_config::printable::printable;
use oh_my_moda_config::settings::HookCommand;
use serde_json::{Map, Value, json};

use super::failure::{self, HookFailure, display_name};
use super::{HookOutcome, HookSource, Hooks};

const EVENT: &str = "PreSkillShellCommand";

const DEFAULT_DENY: &str = "denied by PreSkillShellCommand hook";
const DEFAULT_STOP: &str = "Execution stopped by PreSkillShellCommand hook";
/// `permissionDecision: "ask"` 的拒絕理由（CC 2.1.358 實測）。
const ASK_REASON: &str = "the hook asked for approval, which a skill can't wait for";
/// `permissionDecision: "defer"` 與 `updatedInput` 的拒絕理由（CC 2.1.358 實測）。
const CHANGED_REASON: &str = "the hook changed the command, which isn't supported here";
/// prompt／agent 型 hook 在此事件的拒絕理由（CC 2.1.358 實測）。
const PROMPT_AGENT_REASON: &str = "prompt and agent hooks don't run on PreSkillShellCommand";

/// 送給 hook 的 stdin JSON（FR-113-02、NFR-113-02）。
#[derive(Debug, Clone)]
pub struct PreSkillShellInput<'a> {
    pub session_id: &'a str,
    pub cwd: &'a str,
    pub transcript_path: Option<&'a std::path::Path>,
    pub scratchpad_dir: Option<&'a std::path::Path>,
    pub permission_mode: &'a str,
    pub command_name: &'a str,
    pub command_source: &'a str,
    pub invoked_by: &'a str,
    pub tool_use_id: &'a str,
    pub command: &'a str,
    /// 子代理的 id 與類型；主會話為 None。
    pub agent: Option<(&'a str, &'a str)>,
}

/// 對單條內嵌指令的決策。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum PreSkillShellDecision {
    /// 無決策：照常執行。帶 `if` 的 hook 明示放行時會退回此狀態（D-405：尚未支援 `if` 比對）。
    #[default]
    None,
    /// 明示放行（與無決策相同；hook 只能拒絕，不能取代權限核准）。
    Allow,
    /// 跳過此指令；字串為拒絕理由，空時顯示預設文字（FR-113-08）。
    Deny(String),
    /// `{"continue": false}`：結束回合。
    Stop(String),
}

/// 一條指令經全部 hook 合併後的結果。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PreSkillShellOutcome {
    pub decision: PreSkillShellDecision,
    pub source: HookSource,
    /// 不阻擋的失敗；由呼叫端顯示（FR-113-05：失敗預設放行）。
    pub failures: Vec<String>,
    /// 拒絕來自設了 `onFailure: "block"` 的失敗。
    pub denied_by_failure: bool,
}

impl PreSkillShellDecision {
    /// D-405：帶 `if` 的 hook 不能核准；明示放行退回無決策（照常執行）。
    fn withhold_approval(&mut self) {
        if *self == PreSkillShellDecision::Allow {
            *self = PreSkillShellDecision::None;
        }
    }
}

/// 單一 hook 的中介結果。
#[derive(Debug, Default)]
struct HookVerdict {
    decision: PreSkillShellDecision,
    source: HookSource,
    failure: Option<String>,
    /// 決策來自設了 `"onFailure": "block"` 的失敗。
    denied_by_failure: bool,
}

impl Hooks {
    /// 是否有符合的 `PreSkillShellCommand` hook；matcher 比對工具名稱 `Bash`。
    pub fn has_pre_skill_shell(&self) -> bool {
        self.configured(EVENT) && !self.matching_hooks(EVENT, "Bash").is_empty()
    }

    /// 為單條內嵌指令執行全部符合的 hook，並合併決策（FR-113-01：每條指令各觸發一次）。
    pub async fn run_pre_skill_shell(&self, input: PreSkillShellInput<'_>) -> PreSkillShellOutcome {
        let matched = self.matching_hooks(EVENT, "Bash");
        if matched.is_empty() {
            return PreSkillShellOutcome::default();
        }
        let mut context = json!({
            "hook_event_name": EVENT,
            "tool_name": "Bash",
            "tool_input": { "command": input.command },
            "session_id": input.session_id,
            "cwd": input.cwd,
            "permission_mode": input.permission_mode,
            "tool_use_id": input.tool_use_id,
            "command_name": input.command_name,
            "command_source": input.command_source,
            "invoked_by": input.invoked_by,
        });
        for (key, path) in [
            ("transcript_path", input.transcript_path),
            ("scratchpad_dir", input.scratchpad_dir),
        ] {
            if let Some(path) = path {
                context[key] = json!(path.to_string_lossy());
            }
        }
        if let Some((id, kind)) = input.agent {
            context["agent_id"] = json!(id);
            context["agent_type"] = json!(kind);
        }

        let mut verdicts = Vec::with_capacity(matched.len());
        for matched in &matched {
            let hook = &matched.hook;
            let started = Instant::now();
            let mut verdict = if hook.kind != "command" && hook.kind != "http" {
                // prompt / agent / mcp_tool：Claude Code 無法在此事件執行它們，每條指令皆被拒絕。
                HookVerdict {
                    decision: PreSkillShellDecision::Deny(PROMPT_AGENT_REASON.to_string()),
                    source: matched
                        .plugin_name()
                        .map_or(HookSource::Settings, |n| HookSource::Plugin(printable(n))),
                    failure: None,
                    denied_by_failure: false,
                }
            } else {
                let outcome = self
                    .run_handler(EVENT, matched, &context, self.heartbeat_enabled)
                    .await;
                let mut verdict = judge(hook, outcome, matched.plugin_name());
                verdict.source = matched
                    .plugin_name()
                    .map_or(HookSource::Settings, |n| HookSource::Plugin(printable(n)));
                if hook.condition.is_some() {
                    verdict.decision.withhold_approval();
                }
                verdict
            };
            oh_my_moda_config::debug::log_with("hooks", || {
                let name = display_name(hook);
                format!(
                    "PreSkillShellCommand:{} hook {name:?}: {:?}, took {:?}",
                    input.command_name,
                    verdict.decision,
                    started.elapsed()
                )
            });
            verdicts.push(verdict);
        }
        merge(verdicts)
    }
}

/// 把全部 hook 的判定合併為一條指令的結果。
/// 合併順序：`continue:false` > `deny` > `allow`／無決策；同樣嚴格度時取設定順序的第一個。
fn merge(verdicts: Vec<HookVerdict>) -> PreSkillShellOutcome {
    let mut failures = Vec::new();
    let mut best: Option<HookVerdict> = None;
    for verdict in verdicts {
        failures.extend(verdict.failure.iter().cloned());
        let replace = match &best {
            None => true,
            Some(current) => rank(&verdict.decision) > rank(&current.decision),
        };
        if replace {
            best = Some(verdict);
        }
    }
    let Some(best) = best else {
        return PreSkillShellOutcome::default();
    };
    let decision = best.decision.clone();
    let denied = matches!(decision, PreSkillShellDecision::Deny(_)) && best.denied_by_failure;
    PreSkillShellOutcome {
        decision,
        source: best.source,
        failures,
        denied_by_failure: denied,
    }
}

fn rank(decision: &PreSkillShellDecision) -> u8 {
    match decision {
        PreSkillShellDecision::Stop(_) => 3,
        PreSkillShellDecision::Deny(_) => 2,
        PreSkillShellDecision::Allow => 1,
        PreSkillShellDecision::None => 0,
    }
}

/// 把一個 hook 的執行結果換成該條指令的判定。
fn judge(hook: &HookCommand, outcome: HookOutcome, _plugin: Option<&str>) -> HookVerdict {
    let failure = match outcome {
        HookOutcome::Success { stdout } => match parse(&stdout) {
            Ok(decision) => {
                return HookVerdict {
                    decision,
                    source: HookSource::Settings,
                    failure: None,
                    denied_by_failure: false,
                };
            }
            Err(problem) => Some(HookFailure::InvalidOutput(problem)),
        },
        // exit 2 一律擋下，stdout 中的 allow／updatedInput 無效（FR-113-03、CC 實測）。
        HookOutcome::Exit2 { stderr, .. } => {
            let reason = super::non_empty(stderr).unwrap_or_else(|| DEFAULT_DENY.to_string());
            return HookVerdict {
                decision: PreSkillShellDecision::Deny(reason),
                source: HookSource::Settings,
                failure: None,
                denied_by_failure: false,
            };
        }
        // 合法的判定在非零結束碼時照樣採用；否則當作失敗（fail-open）。
        HookOutcome::Exited {
            code,
            stdout,
            stderr,
        } => {
            if let Ok(decision) = parse(&stdout) {
                if !matches!(decision, PreSkillShellDecision::None) {
                    return HookVerdict {
                        decision,
                        source: HookSource::Settings,
                        failure: None,
                        denied_by_failure: false,
                    };
                }
            }
            Some(HookFailure::Failed { code, stderr })
        }
        HookOutcome::Failed { code, stderr } => Some(HookFailure::Failed { code, stderr }),
        HookOutcome::TimedOut(limit) => Some(HookFailure::TimedOut(limit)),
    };
    match failure {
        Some(ref f) => match f.blocking_detail(hook) {
            Some(reason) => HookVerdict {
                decision: PreSkillShellDecision::Deny(reason),
                source: HookSource::Settings,
                failure: None,
                denied_by_failure: true,
            },
            None => HookVerdict {
                decision: PreSkillShellDecision::None,
                source: HookSource::Settings,
                failure: Some(f.detail()),
                denied_by_failure: false,
            },
        },
        None => HookVerdict {
            decision: PreSkillShellDecision::None,
            source: HookSource::Settings,
            failure: None,
            denied_by_failure: false,
        },
    }
}

/// 把 stdout 解析為該事件的判定。純文字與壞 JSON 視為沒有決策（失敗時預設放行）。
fn parse(stdout: &str) -> Result<PreSkillShellDecision, String> {
    let Ok(Value::Object(output)) = serde_json::from_str::<Value>(stdout.trim()) else {
        return Ok(PreSkillShellDecision::None);
    };

    // hookSpecificOutput.hookEventName 必須與本事件相符（FR-113-03）。
    if let Some(specific) = output.get("hookSpecificOutput").and_then(Value::as_object) {
        if let Some(name) = specific.get("hookEventName").and_then(Value::as_str) {
            if name != EVENT {
                return Ok(PreSkillShellDecision::Deny(String::new()));
            }
        }
    }

    // 頂層 `continue: false` 結束回合（CC：`-p` 回 1，輸出 `Operation stopped by hook: <stopReason>`）。
    if let Some(false) = output.get("continue").and_then(Value::as_bool) {
        return Ok(PreSkillShellDecision::Stop(
            super::stop::text(&output, "stopReason")?.unwrap_or_else(|| DEFAULT_STOP.to_string()),
        ));
    }

    // 頂層 `decision`：`block` 擋下，`approve` 放行，其餘型別或值屬 hook 失敗。
    let mut top: Option<PreSkillShellDecision> = None;
    match output.get("decision") {
        None | Some(Value::Null) => {}
        Some(Value::String(d)) if d == "block" => {
            top = Some(PreSkillShellDecision::Deny(
                reason(&output, "reason").unwrap_or_else(|| "Blocked by hook".to_string()),
            ));
        }
        Some(Value::String(d)) if d == "approve" => top = Some(PreSkillShellDecision::Allow),
        Some(_) => return Err("invalid decision: expected a string".to_string()),
    }

    let mut specific: Option<PreSkillShellDecision> = None;
    if let Some(fields) = output.get("hookSpecificOutput").and_then(Value::as_object) {
        match fields.get("permissionDecision") {
            None | Some(Value::Null) => {}
            Some(Value::String(d)) => {
                let d = d.as_str();
                specific = Some(match d {
                    "allow" => PreSkillShellDecision::Allow,
                    "deny" => PreSkillShellDecision::Deny(
                        reason(fields, "permissionDecisionReason")
                            .unwrap_or_else(|| DEFAULT_DENY.to_string()),
                    ),
                    "ask" => PreSkillShellDecision::Deny(ASK_REASON.to_string()),
                    "defer" => PreSkillShellDecision::Deny(CHANGED_REASON.to_string()),
                    other => {
                        return Err(format!(
                            "invalid permissionDecision {other}: expected one of \"allow\"|\"deny\"|\"ask\"|\"defer\""
                        ));
                    }
                });
            }
            Some(_) => {
                return Err("invalid permissionDecision: expected a string".to_string());
            }
        }
        // 此事件不支援改寫指令：任何 updatedInput 一律擋下（CC 實測）。
        if fields.get("updatedInput").is_some() {
            specific = Some(PreSkillShellDecision::Deny(CHANGED_REASON.to_string()));
        }
    }

    let decision = [top, specific]
        .into_iter()
        .flatten()
        .max_by_key(|d| rank(d))
        .unwrap_or(PreSkillShellDecision::None);
    Ok(decision)
}

fn reason(fields: &Map<String, Value>, key: &str) -> Option<String> {
    fields
        .get(key)
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty())
        .map(str::to_string)
}

#[cfg(test)]
mod tests;
