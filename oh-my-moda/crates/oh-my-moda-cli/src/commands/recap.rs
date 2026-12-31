//! `ommd recap` — generate a one-line session recap (REQ-092).
//!
//! Prints a single-line summary (<= 400 chars) of the session's progress.
//! The manual `/recap` command always works regardless of the `sessionRecap`
//! setting; only the automatic (idle + focus-loss) recap is gated by it
//! (FR-092-04). Recap generation is local and fails silently (NFR-092-01).

use oh_my_moda_agent::cli_session_store::SessionStore;
use oh_my_moda_agent::history::{self, HistoryEntry};
use std::time::Duration;
use uuid::Uuid;

/// Hard cap on recap length in characters (FR-092-01 / FR-092-03).
pub const RECAP_MAX_CHARS: usize = 400;

/// Minimum turns before an automatic recap may be shown (FR-092-02 / AC-092-02).
pub const AUTO_RECAP_MIN_TURNS: u32 = 3;

/// Idle time after the last turn before an automatic recap is eligible
/// (FR-092-01 / AC-092-01).
pub const AUTO_RECAP_IDLE_SECS: u64 = 3 * 60;

/// CLI entry point for `ommd recap [--session-id <uuid>]`.
pub(crate) fn run(session_id: Option<String>) {
    let store = SessionStore::with_default_dir();
    let id = match session_id {
        Some(s) => match Uuid::parse_str(&s) {
            Ok(id) => id,
            Err(_) => {
                eprintln!("Error: `recap` requires a valid --session-id <uuid>");
                std::process::exit(2);
            }
        },
        None => {
            eprintln!("Error: `recap` requires --session-id <uuid>");
            std::process::exit(2);
        }
    };
    println!("{}", oh_my_moda_agent::terminal_text::for_stdout(&generate_summary_for_session(&store, &id)));
}

/// Read a session's history and produce its one-line recap.
pub(crate) fn generate_summary_for_session(store: &SessionStore, id: &Uuid) -> String {
    let path = store.messages_path(id);
    let entries = history::read_history(&path).unwrap_or_default();
    generate_summary(&entries)
}

/// Generate a one-line recap from history entries, capped to RECAP_MAX_CHARS.
///
/// Pure and side-effect free so it can be exercised without a model or network.
pub(crate) fn generate_summary(entries: &[HistoryEntry]) -> String {
    let mut user_turns = 0u32;
    let mut assistant_turns = 0u32;
    let mut last_user: Option<String> = None;
    for e in entries {
        match e {
            HistoryEntry::User { text } => {
                user_turns += 1;
                let shown = oh_my_moda_cli::paste::mark::strip_tags(text);
                last_user = Some(shown.trim().chars().take(60).collect::<String>());
            }
            HistoryEntry::Assistant { .. } => {
                assistant_turns += 1;
            }
            HistoryEntry::ToolResult { .. } | HistoryEntry::Injected { .. } => {}
        }
    }
    let total = user_turns.saturating_add(assistant_turns);
    if total == 0 {
        return cap_chars("尚未有對話紀錄，無法產生摘要。", RECAP_MAX_CHARS);
    }
    let mut out = format!(
        "本會話共 {} 個回合（使用者 {} / 助手 {}）。",
        total, user_turns, assistant_turns
    );
    if let Some(t) = last_user {
        out.push_str(&format!(" 最近使用者輸入：「{}」。", t));
    }
    out.push_str(" 使用 `/recap` 可隨時重新產生摘要。");
    cap_chars(&out, RECAP_MAX_CHARS)
}

/// Cap `s` to at most `max` characters (safe on multi-byte boundaries).
fn cap_chars(s: &str, max: usize) -> String {
    s.chars().take(max).collect()
}

/// Whether an automatic recap should be shown right now.
///
/// Gated by the `sessionRecap` setting, the minimum turn count, the idle
/// duration since the last turn, and "never twice in a row" (FR-092-01/02).
/// 互動迴圈的 `AutoRecap`（`interactive/auto_recap.rs`）在重新聚焦時以此判定。
pub(crate) fn should_show_auto_recap(
    session_recap: bool,
    turn_count: u32,
    idle: Duration,
    recap_shown: bool,
) -> bool {
    session_recap
        && turn_count >= AUTO_RECAP_MIN_TURNS
        && idle >= Duration::from_secs(AUTO_RECAP_IDLE_SECS)
        && !recap_shown
}

/// `/config sessionRecap [on|off]`（FR-092-04）：顯示或切換自動 recap 開關並寫回 settings。
/// 非此指令回傳 `None`（交給一般 `/config`）。
pub(crate) fn config_command(input: &str) -> Option<String> {
    use oh_my_moda_config::{autocompact_window::settings_candidates, session_recap};
    let mut parts = input.split_whitespace();
    if parts.next() != Some("/config") {
        return None;
    }
    let key = parts.next()?;
    if !key.eq_ignore_ascii_case(session_recap::KEY) && !key.eq_ignore_ascii_case("session-recap") {
        return None;
    }
    let state = |on: bool| if on { "on" } else { "off" };
    let Some(arg) = parts.next() else {
        return Some(format!("Session recap: {}（`/config sessionRecap on|off` 切換）", state(session_recap::enabled())));
    };
    let Some(on) = session_recap::parse_toggle(arg) else {
        return Some(format!("用法：/config sessionRecap on|off（收到：{arg}）"));
    };
    let path = session_recap::write_path(&settings_candidates());
    Some(match session_recap::persist(&path, on) {
        Ok(()) => format!("Session recap: {}（已寫入 {}）", state(on), path.display()),
        Err(e) => format!("Error: {e}"),
    })
}

#[cfg(test)]
mod tests;
