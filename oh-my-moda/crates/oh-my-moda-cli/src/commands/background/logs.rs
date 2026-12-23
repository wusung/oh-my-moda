use crate::*;
use crate::commands::background::BackgroundSessionStore;
use oh_my_moda_agent::terminal_text::TerminalFilter;
use std::io::{IsTerminal as _, Write as _};

/// Lines of recent output `ommd logs` prints.
const RECENT_LINES: usize = 200;

/// `ommd logs <id|name>` — print the session's recent terminal output without
/// changing its state (REQ-104 FR-104-03 / AC-104-03).
pub(crate) fn run(id: String, store: &BackgroundSessionStore) {
    let session = store.find_or_err(&id).unwrap_or_else(|e| {
        eprintln!("{e}");
        std::process::exit(1);
    });
    let raw = session.log_path.as_deref().and_then(|p| std::fs::read(p).ok());
    match raw {
        Some(bytes) if !bytes.is_empty() => {
            let recent = recent_lines(&bytes, RECENT_LINES);
            let mut stdout = std::io::stdout();
            let _ = if stdout.is_terminal() {
                stdout.write_all(TerminalFilter::default().push_bytes(recent).as_bytes()) // D-181
            } else {
                stdout.write_all(recent)
            };
        }
        _ => eprintln!("No output recorded for background session {}", session.short_id),
    }
}

/// The tail of `bytes` holding at most `n` lines.
pub(crate) fn recent_lines(bytes: &[u8], n: usize) -> &[u8] {
    let body = bytes.strip_suffix(b"\n").unwrap_or(bytes);
    let start = body
        .iter()
        .enumerate()
        .rev()
        .filter(|(_, b)| **b == b'\n')
        .nth(n.saturating_sub(1))
        .map_or(0, |(i, _)| i + 1);
    &bytes[start..]
}
