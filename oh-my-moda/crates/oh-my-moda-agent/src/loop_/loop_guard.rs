//! 回合上限、no-progress 偵測與進度摘要（D-005、REQ-196）。

use super::max_turns::{self, LimitSource};
use crate::tool::structured_output::{MAX_ATTEMPTS, STRUCTURED_OUTPUT_TOOL_NAME};
use serde_json::Value;

/// D-005: default number of consecutive identical tool calls that triggers
/// the no-progress abort.
const DEFAULT_NO_PROGRESS_LIMIT: u32 = 3;
fn parse_u32_env(var: &str, default: u32) -> u32 {
    match oh_my_moda_config::env::lookup_env(var) {
        Some(v) => match v.trim().parse::<u32>() {
            Ok(n) if n >= 1 => n,
            _ => {
                oh_my_moda_config::terminal_output::print(|| eprintln!("warning: {var}='{v}' is not a valid positive integer; using default {default}"));
                default
            }
        },
        None => default,
    }
}
/// Consecutive identical tool calls tolerated before the no-progress abort.
/// `OMMD_NO_PROGRESS_LIMIT` (integer ≥ 1; legacy `OMD_NO_PROGRESS_LIMIT` honored with a warning) overrides the default of 3.
fn no_progress_limit() -> u32 {
    parse_u32_env("OMMD_NO_PROGRESS_LIMIT", DEFAULT_NO_PROGRESS_LIMIT)
}
fn truncate_str(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        return s.to_string();
    }
    let cut: String = s.chars().take(max).collect();
    format!("{cut}…")
}
/// D-005: per-run guard shared by `run` and `run_streaming` — configurable
/// iteration limit, no-progress detection, and a human-readable progress log
/// used for the graceful-stop summary.
pub(super) struct LoopGuard {
    /// REQ-196：回合上限（`None`＝無上限）與其來源。
    pub(super) max_iterations: Option<u32>,
    pub(super) limit_source: LimitSource,
    no_progress_limit: u32,
    pub(super) progress: Vec<String>,
    last_signature: Option<String>,
    consecutive: u32,
}
impl LoopGuard {
    /// 建立守衛；`agent_max_turns` 來自代理定義的 `maxTurns`，與既有上限取較小者（SA-381 裁決 7）。
    pub(super) fn new(agent_max_turns: Option<u32>) -> Self {
        let (max_iterations, limit_source) = max_turns::resolve_turn_limit();
        let (max_iterations, limit_source) = match (max_iterations, agent_max_turns) {
            // `-p` 預設無上限（`None`），此時代理的值就是較小者。
            (existing, Some(agent)) if existing.map_or(true, |e| agent < e) => {
                (Some(agent), LimitSource::AgentDefinition)
            }
            (existing, _) => (existing, limit_source),
        };
        Self {
            max_iterations,
            limit_source,
            no_progress_limit: no_progress_limit(),
            progress: Vec::new(),
            last_signature: None,
            consecutive: 0,
        }
    }
    /// Register a tool call that is about to be processed. Returns the
    /// consecutive count when the no-progress limit has been reached; the
    /// caller must then abort the loop without executing the repeated call.
    pub(super) fn register_tool_call(&mut self, name: &str, args: &Value) -> Option<u32> {
        let signature = format!(
            "{}\u{0}{}",
            name,
            serde_json::to_string(args).unwrap_or_default()
        );
        if self.last_signature.as_deref() == Some(signature.as_str()) {
            self.consecutive += 1;
        } else {
            self.last_signature = Some(signature);
            self.consecutive = 1;
        }
        // `StructuredOutput` 自己計算失敗次數，第 5 次就結束；相同的錯誤參數不得先被這裡中止（SA-310）。
        let limit = if name == STRUCTURED_OUTPUT_TOOL_NAME { self.no_progress_limit.max(MAX_ATTEMPTS + 1) } else { self.no_progress_limit };
        (self.consecutive >= limit).then_some(self.consecutive)
    }
    /// Record the outcome of a tool call for the progress summary.
    pub(super) fn record(&mut self, name: &str, args: &Value, outcome: &str) {
        let args_str = truncate_str(&serde_json::to_string(args).unwrap_or_default(), 160);
        let outcome_str = truncate_str(outcome, 200);
        self.progress.push(format!("{name}({args_str}) -> {outcome_str}"));
    }
    pub(super) fn progress_summary(&self) -> String {
        if self.progress.is_empty() {
            return "  (no tool calls executed)".to_string();
        }
        self.progress
            .iter()
            .enumerate()
            .map(|(i, p)| format!("  {}. {p}", i + 1))
            .collect::<Vec<_>>()
            .join("\n")
    }
}
