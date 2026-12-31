//! `SessionEnd` hook 的執行與逾時預算（REQ-309 FR-309-08、FR-309-18、FR-309-21；AC-309-13）。
//!
//! 會話結束時執行，每個會話恰好一次。hook 不能擋下結束，也不改變結束碼；全部輸出捨棄。
//! 失敗只回傳訊息，不影響呼叫端。`onFailure` 沒有作用。
use super::failure::{HookFailure, display_name};
use super::{HookOutcome, Hooks};
use oh_my_moda_config::env::lookup_env;
use oh_my_moda_config::settings::HookTimeout;
use serde_json::{Value, json};
use std::path::Path;
use std::time::Duration;

const EVENT: &str = "SessionEnd";

/// 預設總預算（1.5 秒）。
const DEFAULT: Duration = Duration::from_millis(1500);
/// 上限（60 秒）。
const MAX: Duration = Duration::from_secs(60);
/// 逾時環境變數（毫秒）。
const ENV_VAR: &str = "CLAUDE_CODE_SESSIONEND_HOOKS_TIMEOUT_MS";

/// 會話結束時 hook 收到的內容；`Option` 沒有值時省略該欄位。
#[derive(Debug, Clone, Copy, Default)]
pub struct SessionEndInput<'a> {
    pub session_id: &'a str,
    pub cwd: &'a str,
    pub scratchpad_dir: Option<&'a Path>,
    pub transcript_path: Option<&'a Path>,
    pub reason: &'a str,
}

impl Hooks {
    /// 有設定這個事件；reason 在結束時才知道，這裡不比對 matcher。
    pub fn has_session_end(&self) -> bool {
        self.configured(EVENT)
    }

    /// 執行全部符合的 hook，回傳失敗訊息。
    pub async fn run_session_end(&self, input: SessionEndInput<'_>) -> Vec<String> {
        let env = env_ms();
        let mut matched: Vec<_> = self
            .matching_hooks(EVENT, input.reason)
            .into_iter()
            .filter(|m| m.plugin.is_none())
            .collect();
        let context = payload(&input);
        let timeouts: Vec<Duration> = matched
            .iter()
            .filter_map(|m| match m.hook.timeout {
                HookTimeout::After(d) => Some(d),
                _ => None,
            })
            .collect();
        let budget = budget(timeouts.into_iter(), env);
        for m in &mut matched {
            let own = match m.hook.timeout {
                HookTimeout::After(d) => Some(d),
                _ => None,
            };
            let lim = limit(own, env, budget);
            m.hook.timeout = HookTimeout::After(lim);
        }
        let runs = matched.iter().map(|m| self.run_handler(EVENT, m, &context, false));
        let mut failures = Vec::new();
        for (matched, outcome) in matched.iter().zip(futures::future::join_all(runs).await) {
            let hook = &matched.hook;
            match outcome {
                HookOutcome::Success { .. } => {}
                outcome => failures.push(format!(
                    "SessionEnd hook [{}] failed: {}",
                    display_name(hook),
                    failure_detail(outcome)
                )),
            }
        }
        failures
    }
}

fn env_ms() -> Option<Duration> {
    lookup_env(ENV_VAR)
        .map(|v| v.trim().parse::<u64>().ok())
        .flatten()
        .filter(|&ms| ms > 0)
        .map(Duration::from_millis)
}

/// 整體預算：env 有值就用 env；否則 max(DEFAULT, 清單最大值)，上限 MAX。
fn budget(settings: impl Iterator<Item = Duration>, env: Option<Duration>) -> Duration {
    let max_setting = settings.fold(Duration::ZERO, |acc, d| acc.max(d));
    env.unwrap_or(DEFAULT.max(max_setting)).min(MAX)
}

/// 單一 hook 逾時：own.unwrap_or(env.unwrap_or(DEFAULT)).min(budget)。
fn limit(own: Option<Duration>, env: Option<Duration>, budget: Duration) -> Duration {
    own.unwrap_or(env.unwrap_or(DEFAULT)).min(budget)
}

fn failure_detail(outcome: HookOutcome) -> String {
    match outcome {
        HookOutcome::Exit2 { stderr, .. } => HookFailure::Failed { code: Some(2), stderr }.detail(),
        HookOutcome::Exited { code, stderr, .. } => HookFailure::Failed { code, stderr }.detail(),
        HookOutcome::Failed { code, stderr } => HookFailure::Failed { code, stderr }.detail(),
        HookOutcome::TimedOut(limit) => HookFailure::TimedOut(limit).detail(),
        HookOutcome::Success { .. } => String::new(),
    }
}

fn payload(input: &SessionEndInput<'_>) -> Value {
    let mut out = json!({
        "hook_event_name": EVENT,
        "session_id": input.session_id,
        "cwd": input.cwd,
        "reason": input.reason,
    });
    for (key, path) in [("scratchpad_dir", input.scratchpad_dir), ("transcript_path", input.transcript_path)] {
        if let Some(path) = path {
            out[key] = json!(path.to_string_lossy());
        }
    }
    out
}

#[cfg(test)]
mod tests;
