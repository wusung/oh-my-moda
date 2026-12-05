//! Persisted conversation history for session resume (REQ-010 / FR-010-07~14).
//!
//! The history file lives next to the session record:
//! `<session-id>.messages.jsonl` (one JSON object per line).
//!
//! Injection (REQ-010 / FR-010-07):
//! - On resume, the stored entries are rebuilt into `Generation` values and
//!   inserted between the system prompt and the current user input.
//! - The token budget defaults to `min(context_window * 50%, 32_000)` and can be
//!   overridden with the `OMMD_HISTORY_BUDGET` environment variable (integer,
//!   `0` = unlimited). Parse failures fall back to the default with a warning.
//! - When the budget is exceeded, the *oldest* whole message groups (turns) are
//!   dropped first, keeping tool_use/tool_result pairs intact (FR-010-09). A
//!   truncation marker is inserted (as a system-role generation) afterwards.
//! - History is never pinned to the first user message.
//!
//! OMMD_DEBUG=1 prints the injection summary (injected count/tokens, truncation)
//! to stderr.

use oh_my_moda_model::traits::Generation;
use serde::{Deserialize, Serialize};
use std::fs::{self, OpenOptions};
use std::io::{self, BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

/// Prefix used to tag the truncation marker message so
/// `format_messages_for_openai` can route it to the system channel
/// (NFR-010-06: the marker is not disguised as a user/assistant message).
pub const TRUNCATION_MARKER_PREFIX: &str = "\u{0}ommd:history-truncated\u{0} ";

/// Assumed context window in tokens when no model-specific value is known.
pub const DEFAULT_CONTEXT_WINDOW: u64 = 128_000;
/// Default history budget: `min(DEFAULT_CONTEXT_WINDOW * 50%, 32_000)` = 32_000.
pub const DEFAULT_HISTORY_BUDGET: u64 = 32_000;

pub fn default_history_budget() -> u64 {
    DEFAULT_HISTORY_BUDGET
}

/// A single recorded conversation entry, in transcript order.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum HistoryEntry {
    User { text: String },
    Assistant {
        text: String,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        tool_calls: Vec<HistoryToolCall>,
    },
    ToolResult { tool_call_id: String, content: String },
}

/// Serializable mirror of `oh_my_moda_model::traits::ToolCall`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HistoryToolCall {
    pub id: String,
    pub name: String,
    pub arguments: serde_json::Value,
}

impl HistoryEntry {
    /// Rebuild this entry as a `Generation` for injection into the prompt.
    pub fn to_generation(&self) -> Generation {
        match self {
            HistoryEntry::User { text } => Generation {
                usage: None,
                text: text.clone(),
                tool_calls: Vec::new(),
            },
            HistoryEntry::Assistant { text, tool_calls } => Generation {
                usage: None,
                text: text.clone(),
                tool_calls: tool_calls
                    .iter()
                    .map(|tc| oh_my_moda_model::traits::ToolCall {
                        id: tc.id.clone(),
                        name: tc.name.clone(),
                        args: tc.arguments.clone(),
                    })
                    .collect(),
            },
            HistoryEntry::ToolResult { tool_call_id, content } => Generation {
                usage: None,
                text: format!("\u{0}TOOL_CALL_ID:{}\n{}", tool_call_id, content),
                tool_calls: Vec::new(),
            },
        }
    }
}

/// Rough token estimate: ~4 chars per token (same order of magnitude as the
/// rest of the codebase's heuristics). Always at least 1 for non-empty input.
pub fn estimate_tokens(s: &str) -> u64 {
    let chars = s.chars().count() as u64;
    if chars == 0 {
        0
    } else {
        chars.div_ceil(4)
    }
}

/// Approximate token footprint of one history entry (content + overhead).
pub fn entry_tokens(e: &HistoryEntry) -> u64 {
    match e {
        HistoryEntry::User { text } => estimate_tokens(text) + 4,
        HistoryEntry::Assistant { text, tool_calls } => {
            let mut t = estimate_tokens(text) + 4;
            for tc in tool_calls {
                t += estimate_tokens(&tc.id)
                    + estimate_tokens(&tc.name)
                    + estimate_tokens(&tc.arguments.to_string())
                    + 8;
            }
            t
        }
        HistoryEntry::ToolResult {
            tool_call_id,
            content,
        } => estimate_tokens(tool_call_id) + estimate_tokens(content) + 6,
    }
}

/// Split entries into turns: a new turn starts at each `User` entry.
/// Returns (start, end) index pairs covering the whole slice.
fn turn_boundaries(entries: &[HistoryEntry]) -> Vec<(usize, usize)> {
    let mut turns = Vec::new();
    if entries.is_empty() {
        return turns;
    }
    let mut start = 0;
    for (i, e) in entries.iter().enumerate().skip(1) {
        if matches!(e, HistoryEntry::User { .. }) {
            turns.push((start, i));
            start = i;
        }
    }
    turns.push((start, entries.len()));
    turns
}

/// Result of truncating a history to fit the token budget.
#[derive(Debug, Clone, PartialEq)]
pub struct TruncationOutcome {
    /// The entries to inject (oldest dropped first, whole turns).
    pub kept: Vec<HistoryEntry>,
    /// Number of entries dropped from the front.
    pub dropped_messages: usize,
    /// Estimated tokens dropped from the front.
    pub dropped_tokens: u64,
    /// Whether any truncation happened.
    pub truncated: bool,
}

/// Drop the oldest whole turns until the total fits `budget`.
///
/// Guarantees:
/// - tool_use/tool_result pairs are never split (turns are atomic);
/// - the kept prefix always starts at a `User` entry when any User entry is
///   kept (an orphaned leading ToolResult is also dropped);
/// - at least the newest turn is kept even if it exceeds the budget.
pub fn truncate_to_budget(entries: &[HistoryEntry], budget: u64) -> TruncationOutcome {
    let total: u64 = entries.iter().map(entry_tokens).sum();
    if total <= budget {
        return TruncationOutcome {
            kept: entries.to_vec(),
            dropped_messages: 0,
            dropped_tokens: 0,
            truncated: false,
        };
    }

    let turns = turn_boundaries(entries);
    let mut kept_from = entries.len();
    let mut acc: u64 = 0;
    for &(start, end) in turns.iter().rev() {
        let turn_tokens: u64 = entries[start..end].iter().map(entry_tokens).sum();
        if acc > 0 && acc.saturating_add(turn_tokens) > budget {
            break;
        }
        acc = acc.saturating_add(turn_tokens);
        kept_from = start;
    }

    // Never start mid-tool-group: advance to the next User boundary.
    let mut start = kept_from;
    while start < entries.len() && !matches!(entries[start], HistoryEntry::User { .. }) {
        start += 1;
    }

    let kept = entries[start..].to_vec();
    let kept_tokens: u64 = kept.iter().map(entry_tokens).sum();
    TruncationOutcome {
        kept,
        dropped_messages: start,
        dropped_tokens: total.saturating_sub(kept_tokens),
        truncated: start > 0,
    }
}

/// Resolve the injection budget from the environment.
///
/// `OMMD_HISTORY_BUDGET` (legacy `OMD_HISTORY_BUDGET` honored with a warning):
/// - unset / empty → default (`min(context_window * 50%, 32_000)` = 32_000)
/// - `0` → unlimited (u64::MAX)
/// - integer → that value
/// - anything else → default + stderr warning
pub fn resolve_history_budget() -> u64 {
    match oh_my_moda_config::env::lookup_env("OMMD_HISTORY_BUDGET") {
        Some(raw) => {
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                return default_history_budget();
            }
            match trimmed.parse::<u64>() {
                Ok(0) => u64::MAX,
                Ok(n) => n,
                Err(_) => {
                    eprintln!(
                        "ommd: OMMD_HISTORY_BUDGET='{}' is not a valid integer; using default ({} tokens)",
                        raw,
                        default_history_budget()
                    );
                    default_history_budget()
                }
            }
        }
        None => default_history_budget(),
    }
}

/// Build the truncation marker generation (system role after translation).
pub fn truncation_marker(dropped_messages: usize, dropped_tokens: u64) -> Generation {
    Generation {
        usage: None,
        text: format!(
            "{}[ommd] Earlier conversation truncated: {} earlier message(s) (~{} tokens) omitted to fit the history budget.",
            TRUNCATION_MARKER_PREFIX, dropped_messages, dropped_tokens
        ),
        tool_calls: Vec::new(),
    }
}

/// Appends entries to `<session-id>.messages.jsonl` and keeps an in-memory
/// snapshot for injection. Cheap to clone (shares the buffer).
#[derive(Clone)]
pub struct HistoryRecorder {
    path: PathBuf,
    entries: Arc<Mutex<Vec<HistoryEntry>>>,
    file_ok: bool,
}

impl HistoryRecorder {
    /// Open (or create) the history file at `path`, seeding the in-memory
    /// buffer with `initial` (the entries read at resume time).
    pub fn open(path: PathBuf, initial: Vec<HistoryEntry>) -> Self {
        let file_ok = path
            .parent()
            .map(|p| fs::create_dir_all(p).is_ok())
            .unwrap_or(false);
        Self {
            path,
            entries: Arc::new(Mutex::new(initial)),
            file_ok,
        }
    }

    /// Snapshot of all recorded entries (original + appended).
    pub fn snapshot(&self) -> Vec<HistoryEntry> {
        self.entries.lock().map(|g| g.clone()).unwrap_or_default()
    }

    /// Append one entry to the file and the in-memory buffer.
    pub fn record(&self, entry: HistoryEntry) {
        if let Ok(mut guard) = self.entries.lock() {
            guard.push(entry.clone());
        }
        if !self.file_ok {
            return;
        }
        if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(&self.path) {
            if let Ok(line) = serde_json::to_string(&entry) {
                let _ = writeln!(f, "{}", line);
            }
        }
    }
}

/// Read a history JSONL file. Missing file → empty history. Corrupt lines
/// are skipped (best effort).
pub fn read_history(path: &Path) -> io::Result<Vec<HistoryEntry>> {
    if !path.exists() {
        return Ok(Vec::new());
    }
    let f = fs::File::open(path)?;
    let mut out = Vec::new();
    for line in BufReader::new(f).lines() {
        let line = line?;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        match serde_json::from_str::<HistoryEntry>(trimmed) {
            Ok(e) => out.push(e),
            Err(_) => continue,
        }
    }
    Ok(out)
}

/// Format a unix timestamp as `YYYY-MM-DD HH:MM:SS UTC` (for the picker).
pub fn format_unix_utc(secs: u64) -> String {
    const SECS_PER_DAY: u64 = 86_400;
    let days = (secs / SECS_PER_DAY) as i64;
    let sod = secs % SECS_PER_DAY;
    let (h, mi, s) = (sod / 3600, (sod % 3600) / 60, sod % 60);
    // Howard Hinnant's civil_from_days algorithm.
    let z = days + 719_468;
    let era = if z >= 0 {
        z.div_euclid(146_097)
    } else {
        (z - 146_096).div_euclid(146_097)
    };
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!("{:04}-{:02}-{:02} {:02}:{:02}:{:02} UTC", y, m, d, h, mi, s)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn user(text: &str) -> HistoryEntry {
        HistoryEntry::User {
            text: text.to_string(),
        }
    }

    fn assistant(text: &str) -> HistoryEntry {
        HistoryEntry::Assistant {
            text: text.to_string(),
            tool_calls: Vec::new(),
        }
    }

    fn tool_result(id: &str, content: &str) -> HistoryEntry {
        HistoryEntry::ToolResult {
            tool_call_id: id.to_string(),
            content: content.to_string(),
        }
    }

    fn assistant_with_tool(id: &str) -> HistoryEntry {
        HistoryEntry::Assistant {
            text: String::new(),
            tool_calls: vec![HistoryToolCall {
                id: id.to_string(),
                name: "Bash".to_string(),
                arguments: serde_json::json!({"command": "ls"}),
            }],
        }
    }

    #[test]
    fn estimate_tokens_non_empty() {
        assert_eq!(estimate_tokens(""), 0);
        assert_eq!(estimate_tokens("abcd"), 1);
        assert_eq!(estimate_tokens("abcde"), 2);
    }

    #[test]
    fn budget_env_resolution() {
        // Single test: these cases mutate the shared OMMD_HISTORY_BUDGET env var,
        // so they must not run concurrently with each other.
        // SAFETY: single-threaded access to this variable within this test; no other
        // test in this binary reads or writes OMMD_HISTORY_BUDGET.
        unsafe {
            std::env::set_var("OMMD_HISTORY_BUDGET", "0");
            assert_eq!(resolve_history_budget(), u64::MAX);
            std::env::set_var("OMMD_HISTORY_BUDGET", "not-a-number");
            assert_eq!(resolve_history_budget(), default_history_budget());
            std::env::set_var("OMMD_HISTORY_BUDGET", "1234");
            assert_eq!(resolve_history_budget(), 1234);
            std::env::remove_var("OMMD_HISTORY_BUDGET");
        }
        assert_eq!(resolve_history_budget(), default_history_budget());
    }

    #[test]
    fn default_budget_is_min_half_context_and_32k() {
        assert_eq!(default_history_budget(), 32_000);
        assert_eq!(DEFAULT_CONTEXT_WINDOW / 2, 64_000);
    }

    #[test]
    fn truncate_keeps_everything_when_under_budget() {
        let entries = vec![user("hello"), assistant("hi")];
        let out = truncate_to_budget(&entries, 10_000);
        assert_eq!(out.kept, entries);
        assert!(!out.truncated);
        assert_eq!(out.dropped_messages, 0);
    }

    #[test]
    fn truncate_drops_oldest_whole_turns() {
        // turn 1: user + assistant (large), turn 2: user + assistant
        let big = "x".repeat(400); // ~100 tokens
        let entries = vec![
            user(&big),
            assistant(&big),
            user("second"),
            assistant("answer"),
        ];
        let turn1 = entry_tokens(&entries[0]) + entry_tokens(&entries[1]);
        let budget = turn1 + entry_tokens(&entries[2]); // fits turn1 partially; keep only turn 2
        let out = truncate_to_budget(&entries, budget);
        assert!(out.truncated);
        assert_eq!(out.kept, entries[2..].to_vec());
        assert!(matches!(out.kept[0], HistoryEntry::User { .. }));
    }

    #[test]
    fn truncate_never_splits_tool_group() {
        let big = "y".repeat(10_000); // ~2500 tokens
        let entries = vec![
            user(&big),
            assistant_with_tool("call_1"),
            tool_result("call_1", &big),
            user("next"),
            assistant("done"),
        ];
        // Budget only fits the last turn.
        let last = entry_tokens(&entries[3]) + entry_tokens(&entries[4]);
        let out = truncate_to_budget(&entries, last);
        assert_eq!(out.kept, entries[3..].to_vec());
        // No orphan tool_result without its tool_use.
        let has_tool_result = out.kept.iter().any(|e| matches!(e, HistoryEntry::ToolResult { .. }));
        let has_tool_call = out.kept.iter().any(|e| matches!(e, HistoryEntry::Assistant { tool_calls, .. } if !tool_calls.is_empty()));
        assert_eq!(has_tool_result, has_tool_call);
    }

    #[test]
    fn truncate_kept_always_starts_with_user_or_empty() {
        let entries = vec![assistant("orphan assistant"), user("real user")];
        let out = truncate_to_budget(&entries, 1);
        assert!(out.kept.iter().all(|e| matches!(e, HistoryEntry::User { .. } | HistoryEntry::Assistant { .. })));
        assert!(out.kept.is_empty() || matches!(out.kept[0], HistoryEntry::User { .. }));
    }

    #[test]
    fn truncate_keeps_newest_turn_even_if_over_budget() {
        let big = "z".repeat(400_000); // ~100k tokens
        let entries = vec![user("small"), assistant("small"), user(&big)];
        let out = truncate_to_budget(&entries, 10);
        assert_eq!(out.kept, vec![entries[2].clone()]);
    }

    #[test]
    fn history_roundtrip_through_recorder() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("abc.messages.jsonl");
        let rec = HistoryRecorder::open(path.clone(), Vec::new());
        rec.record(user("hello"));
        rec.record(assistant_with_tool("c1"));
        rec.record(tool_result("c1", "ok"));
        let back = read_history(&path).unwrap();
        assert_eq!(back.len(), 3);
        assert_eq!(back[0], user("hello"));
        assert!(matches!(&back[2], HistoryEntry::ToolResult { tool_call_id, .. } if tool_call_id == "c1"));
    }

    #[test]
    fn read_history_skips_corrupt_lines() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("m.messages.jsonl");
        std::fs::write(&path, "{\"type\":\"user\",\"text\":\"ok\"}\nnot-json\n").unwrap();
        let back = read_history(&path).unwrap();
        assert_eq!(back, vec![user("ok")]);
    }

    #[test]
    fn read_history_missing_file_is_empty() {
        let dir = tempfile::tempdir().unwrap();
        let back = read_history(&dir.path().join("nope.messages.jsonl")).unwrap();
        assert!(back.is_empty());
    }

    #[test]
    fn marker_has_prefix() {
        let g = truncation_marker(3, 123);
        assert!(g.text.starts_with(TRUNCATION_MARKER_PREFIX));
        assert!(g.tool_calls.is_empty());
    }

    #[test]
    fn format_unix_utc_known_date() {
        // 1970-01-02 00:00:00 UTC == 86400
        assert_eq!(format_unix_utc(86_400), "1970-01-02 00:00:00 UTC");
        // 2026-12-05 00:00:00 UTC
        assert_eq!(format_unix_utc(1_796_428_800), "2026-12-05 00:00:00 UTC");
    }
}
