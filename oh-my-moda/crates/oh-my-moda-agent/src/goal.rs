//! `ommd /goal` — session-scoped completion-condition loop (REQ-091).
//!
//! `/goal <condition>` sets a completion condition. At the end of every
//! interactive round the condition is evaluated against the conversation by a
//! small fast model, yielding one of three verdicts:
//!   - Not yet met  → continue the loop, reason fed back as guidance
//!   - Met         → clear the goal and record `achieved`
//!   - Impossible  → clear the goal and record `failed` + reason
//!
//! This module holds the pure domain logic (state, verdict parsing, gating,
//! evaluation orchestration). The CLI wires it into the interactive loop and
//! persists/restores it across sessions (REQ-038 resume).

use crate::history::HistoryEntry;
use oh_my_moda_config::settings::Settings;
use oh_my_moda_model::traits::Model;
use crate::terminal_text::for_stdout;
use serde::{Deserialize, Serialize};
use std::fmt::Write;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

pub mod checkin;
pub mod errors;
pub mod evaluator;
pub mod stall;
pub mod transcript;

/// Maximum condition length in characters (FR-091-01).
pub const GOAL_MAX_CONDITION_CHARS: usize = 4000;

/// Default first check-in interval in minutes (FR-091-07).
pub const GOAL_DEFAULT_CHECKIN_MINUTES: u64 = 30;

/// Maximum number of proactive check-ins in an interactive session (FR-091-07).
pub const GOAL_MAX_CHECKINS: u32 = 3;

/// Evaluation verdict returned by the small fast model (FR-091-02).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GoalVerdict {
    /// Condition not yet satisfied; keep evaluating.
    NotYetMet,
    /// Condition satisfied; goal achieved.
    Met,
    /// Condition cannot be satisfied; goal failed.
    Impossible,
}

impl std::fmt::Display for GoalVerdict {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            GoalVerdict::NotYetMet => write!(f, "Not yet met"),
            GoalVerdict::Met => write!(f, "Met"),
            GoalVerdict::Impossible => write!(f, "Impossible"),
        }
    }
}

/// Goal lifecycle status (FR-091-03).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GoalStatus {
    /// Goal is active and being evaluated each round.
    Active,
    /// Goal was cleared because the condition was met.
    Met,
    /// Goal was cleared because the condition was judged impossible.
    Impossible,
    /// Goal was cleared after an unrecoverable error.
    Failed,
}

/// Persisted outcome of a resolved goal (FR-091-03 / FR-091-05).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GoalOutcome {
    pub status: GoalStatus,
    /// Human-readable reason recorded with Met / Impossible / Failed.
    pub reason: Option<String>,
    /// Evaluated rounds count at resolution time.
    pub rounds: u64,
    /// Elapsed seconds at resolution time.
    pub elapsed_seconds: u64,
}

/// The mutable goal state for a single session.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GoalState {
    /// The completion condition (≤ GOAL_MAX_CONDITION_CHARS chars).
    pub condition: String,
    /// Current lifecycle status.
    pub status: GoalStatus,
    /// Unix epoch seconds when the goal was (re)set.
    pub started_at: u64,
    /// Number of evaluation rounds performed.
    pub rounds: u64,
    /// Evaluation tokens spent (best-effort; reported by the model).
    pub tokens: u64,
    /// Most recent evaluator reason.
    pub last_reason: Option<String>,
    /// Recorded outcome once the goal is resolved (Met / Impossible / Failed).
    pub outcome: Option<GoalOutcome>,
    /// First check-in interval in minutes (env override, default 30).
    pub checkin_minutes: u64,
    /// Number of proactive check-ins already sent this session.
    pub checkins_sent: u32,
    /// Consecutive rounds without any tool use (stall guard, FR-091-08).
    #[serde(default)]
    pub idle_rounds: u32,
    /// Tool-call count seen at the end of the previous round (FR-091-08).
    #[serde(default)]
    pub last_tool_calls: Option<usize>,
    /// Automatic retries spent on the current failing round (FR-091-09).
    #[serde(default)]
    pub retries: u32,
    /// Unix seconds since which the goal has been waiting on background work
    /// (reset after every check-in, FR-091-07).
    #[serde(default)]
    pub waiting_since: Option<u64>,
}

impl Default for GoalState {
    fn default() -> Self {
        Self {
            condition: String::new(),
            status: GoalStatus::Active,
            started_at: now_unix(),
            rounds: 0,
            tokens: 0,
            last_reason: None,
            outcome: None,
            checkin_minutes: GOAL_DEFAULT_CHECKIN_MINUTES,
            checkins_sent: 0,
            idle_rounds: 0,
            last_tool_calls: None,
            retries: 0,
            waiting_since: None,
        }
    }
}

impl GoalState {
    /// True while the goal is still being pursued (not yet resolved).
    pub fn is_active(&self) -> bool {
        matches!(self.status, GoalStatus::Active)
    }
}

/// True when `goal` holds an active (unresolved) goal.
pub fn is_active(goal: &Option<GoalState>) -> bool {
    goal.as_ref().is_some_and(GoalState::is_active)
}

/// Result of attempting to set a goal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GoalSetResult {
    /// A new goal was set, replacing any previous one.
    Set,
    /// The condition was empty (goal left untouched).
    Empty,
    /// The condition exceeded `GOAL_MAX_CONDITION_CHARS` (goal left untouched).
    TooLong,
}

/// Parse the evaluator's free-text reply into a verdict + reason.
///
/// The evaluator is instructed to reply with one of the three verdict tokens
/// followed by a reason. We accept case-insensitive leading tokens.
pub fn parse_verdict(reply: &str) -> (GoalVerdict, String) {
    let trimmed = reply.trim();
    let lower = trimmed.to_lowercase();
    let (verdict, rest) = if lower.starts_with("met") {
        (GoalVerdict::Met, &trimmed[3..])
    } else if lower.starts_with("impossible") {
        (GoalVerdict::Impossible, &trimmed[10..])
    } else if lower.starts_with("not yet met") || lower.starts_with("notyetmet") {
        (GoalVerdict::NotYetMet, &trimmed[11..])
    } else if lower.starts_with("not yet") {
        (GoalVerdict::NotYetMet, &trimmed[7..])
    } else {
        // Unknown reply: treat conservatively as Not yet met so the goal is
        // not falsely resolved (NFR-091-04: evaluator failure must not be
        // misjudged as Impossible).
        (GoalVerdict::NotYetMet, trimmed)
    };
    let reason = rest
        .trim_start_matches(|c: char| c == ':' || c == '：')
        .trim_start()
        .trim()
        .to_string();
    (verdict, reason)
}

/// Elapsed seconds since `started_at`.
pub fn elapsed_seconds(started_at: u64) -> u64 {
    now_unix().saturating_sub(started_at)
}

/// Current Unix epoch seconds.
pub fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Build the evaluation prompt sent to the small fast model.
///
/// The evaluator must not call tools and must judge only from the
/// conversation (FR-091-02 / FR-091-04).
pub fn build_evaluation_prompt(condition: &str, conversation: &str) -> String {
    format!(
        "你是 Goal 完成條件評估器。\n\
         條件：{condition}\n\
         以下是本會話迄今的對話（僅供判斷，不可呼叫任何工具）：\n\
         {conversation}\n\
         請判斷條件是否已由對話中的助手輸出證明達成。只回覆下列三種判語之一，\
         並附一句理由：\n\
         - Met（條件已達成）\n\
         - Not yet met（尚未達成，理由作為下一回合指引）\n\
         - Impossible（條件不可能達成，並說明理由）\n\
         範例：Met：auth 測試全部通過。",
    )
}

/// 將紀錄的對話條目格式化為供評估模型閱讀的對話字串（FR-091-02）。
/// 評估器僅從對話判斷：使用者輸入與助手輸出（含工具呼叫與結果）皆納入，
/// 好讓「助手輸出可證明的事實」型條件能被正確判斷。
pub fn format_conversation(entries: &[HistoryEntry]) -> String {
    let mut out = String::new();
    for e in entries {
        match e {
            HistoryEntry::User { text } => {
                out.push_str("使用者：");
                out.push_str(text);
                out.push('\n');
            }
            HistoryEntry::Assistant { text, tool_calls, .. } => {
                out.push_str("助手：");
                out.push_str(text);
                out.push('\n');
                for tc in tool_calls {
                    out.push_str(&format!("  工具：{} {} {}\n", tc.id, tc.name, tc.arguments));
                }
            }
            HistoryEntry::Injected { text } => out.push_str(&format!("系統附加：{text}\n")),
            HistoryEntry::ToolResult { tool_call_id, content, .. } => {
                out.push_str(&format!("工具結果 {}：{content}\n", tool_call_id));
            }
        }
    }
    out
}

/// Accessor for the current goal state (FR-091-05).
pub fn goal_state(goal: &Option<GoalState>) -> Option<&GoalState> {
    goal.as_ref()
}

/// `/goal` 無參數時的顯示文字，結尾沒有換行（互動模式與 `-p` 共用，FR-091-03）。
pub fn goal_show_text(goal: &Option<GoalState>) -> String {
    let mut out = String::new();
    match goal_state(goal) {
        Some(g) => {
            writeln!(out, "Goal: {}", g.condition).unwrap();
            writeln!(out, "Status: {:?}", g.status).unwrap();
            writeln!(out, "Elapsed: {}s", elapsed_seconds(g.started_at)).unwrap();
            writeln!(out, "Rounds: {}", g.rounds).unwrap();
            writeln!(out, "Tokens: {}", g.tokens).unwrap();
            if let Some(r) = &g.last_reason {
                writeln!(out, "Last reason: {}", for_stdout(r)).unwrap();
            }
            if let Some(o) = &g.outcome {
                write!(out, "Outcome: {:?} after {} rounds ({}s)", o.status, o.rounds, o.elapsed_seconds).unwrap();
                if let Some(r) = &o.reason {
                    write!(out, " — {}", for_stdout(r)).unwrap();
                }
                writeln!(out).unwrap();
            }
        }
        None => out.push_str("No goal set."),
    }
    out.truncate(out.trim_end_matches('\n').len());
    out
}

/// Set (or replace) the active goal (FR-091-01).
pub fn set_goal(goal: &mut Option<GoalState>, condition: String) -> GoalSetResult {
    if condition.trim().is_empty() {
        return GoalSetResult::Empty;
    }
    if condition.chars().count() > GOAL_MAX_CONDITION_CHARS {
        return GoalSetResult::TooLong;
    }
    *goal = Some(GoalState {
        condition,
        checkin_minutes: checkin::checkin_minutes_from_env(),
        ..GoalState::default()
    });
    GoalSetResult::Set
}

/// Resolve the active goal and keep a resolved outcome record (FR-091-03).
/// Used for Met / Impossible resolutions so `/goal` can later display the
/// achievement/failed record. Returns the previous condition, or None.
pub fn resolve_goal(
    goal: &mut Option<GoalState>,
    status: GoalStatus,
    reason: Option<String>,
) -> Option<String> {
    let prev = goal.take();
    let Some(g) = prev else { return None; };
    let outcome = Some(GoalOutcome {
        status,
        reason: reason.clone(),
        rounds: g.rounds,
        elapsed_seconds: elapsed_seconds(g.started_at),
    });
    let condition = g.condition.clone();
    *goal = Some(GoalState {
        status,
        last_reason: reason,
        outcome,
        ..g
    });
    Some(condition)
}

/// Drop the active goal entirely (user-initiated `/goal clear`, FR-091-06).
/// Returns the cleared condition, or None if none was set.
pub fn drop_goal(goal: &mut Option<GoalState>) -> Option<String> {
    goal.take().map(|g| g.condition)
}

/// Evaluate the active goal against the conversation (FR-091-02 / FR-091-03).
/// Calls the session model as the small fast evaluator; on any error the goal
/// is retained and a reason message is returned (NFR-091-04).
pub async fn evaluate(
    goal: &mut Option<GoalState>,
    conversation: &str,
    settings: &Settings,
    model: &Arc<dyn Model>,
) -> Option<String> {
    let g = match goal.as_mut() {
        Some(g) if matches!(g.status, GoalStatus::Active) => g,
        _ => return None,
    };
    let condition = g.condition.clone();
    let prompt = build_evaluation_prompt(&condition, conversation);
    // FR-091-14：評估走 small fast model（OMMD_DEFAULT_HAIKU_MODEL 可覆寫），
    // 評估器不帶任何工具（FR-091-04）。
    let evaluator = evaluator::evaluator_model(settings, model);
    match evaluator.generate(&prompt, None).await {
        Ok(generation) => {
            let (verdict, reason) = parse_verdict(&generation.text);
            g.rounds = g.rounds.saturating_add(1);
            // NFR-091-01：評估 token（輸入＋輸出）單獨計量。
            let spent = generation.usage.map(|u| u.input_tokens + u.output_tokens).unwrap_or(0);
            g.tokens = g.tokens.saturating_add(spent);
            g.last_reason = Some(reason.clone());
            match verdict {
                GoalVerdict::Met => {
                    let cond = resolve_goal(goal, GoalStatus::Met, Some(reason.clone()));
                    Some(format!("Goal achieved: {}\n{}", cond.unwrap_or_default(), reason))
                }
                GoalVerdict::Impossible => {
                    let cond = resolve_goal(goal, GoalStatus::Impossible, Some(reason.clone()));
                    Some(format!(
                        "Goal failed (impossible): {}\n{}",
                        cond.unwrap_or_default(),
                        reason
                    ))
                }
                GoalVerdict::NotYetMet => Some(format!("Goal not yet met: {reason}")),
            }
        }
        Err(e) => Some(format!("Goal evaluation error: {}; goal retained.", crate::api_error::for_stdout(&e))),
    }
}

#[cfg(test)]
mod tests;
