//! SA-154: interactive-mode rendering.
//!
//! Single module for every rendering addition to the interactive session
//! (REQ-154). No TUI framework; plain text plus optional ANSI SGR.
//!
//! Behaviour contract:
//! - User echo keeps the `> ` prefix (OQ-1 / FR-154-02). A TTY stdin runs in
//!   raw mode from the first prompt to the end of the session (REQ-285,
//!   replacing the D-018 cooked-mode contract): ICANON/ECHO/ISIG are off,
//!   OPOST stays on, and `crate::line_editor` reads every key itself, echoes
//!   it immediately and handles Backspace per character (CJK width 2).
//!   Keys typed while the model is answering are buffered by the line
//!   editor's reader thread and are NOT echoed then; they are drawn once into
//!   the next prompt's input line, so nothing is ever shown twice
//!   (FR-154-04/05 kept). Lines typed before raw mode was entered were
//!   already echoed by the kernel and are not echoed again. Bracketed paste
//!   (DECSET 2004) is on while raw; termios and `ESC[?2004l` are restored on
//!   every exit path (guard, atexit, panic hook, SIGTERM/SIGHUP).
//!   Non-TTY stdin: no raw mode, no prompt, no echo, assistant text only
//!   (FR-154-12).
//! - Assistant answers are wrapped in a blank line, a literal `assistant`
//!   marker line, the answer, and a trailing blank line (FR-154-01/02).
//!   The marker is a fixed, greppable ASCII string.
//! - Colours are emitted only when stdout is a TTY AND `NO_COLOR` is unset
//!   or empty (NFR-154-02). The marker text itself is never altered by
//!   colouring beyond surrounding SGR codes.
//! - Pre-typed input is capped at [`PRETYPE_BUFFER_MAX`] bytes; excess is
//!   truncated with a one-line warning (NFR-154-04).

use std::io::{self, IsTerminal, Write};
use crossterm::terminal::size as terminal_size;
use oh_my_moda_config::settings::PermissionMode;

/// Literal, greppable assistant marker line (OQ-1).
pub const ASSISTANT_MARKER: &str = "assistant";

/// NFR-154-04: cap on the size of a single buffered input line, in bytes.
/// Input is consumed line-by-line and never accumulated, so this bounds the
/// memory any one (pre-typed or not) line can occupy.
pub const PRETYPE_BUFFER_MAX: usize = 64 * 1024;

/// True when colour output is allowed: stdout is a TTY and `NO_COLOR` is
/// unset or empty (<https://no-color.org/>).
pub fn color_enabled() -> bool {
    io::stdout().is_terminal()
        && std::env::var_os("NO_COLOR").map(|v| v.is_empty()).unwrap_or(true)
}

fn tint(code: &str, s: &str) -> String {
    if color_enabled() {
        format!("\x1b[{code}m{s}\x1b[0m")
    } else {
        s.to_string()
    }
}

/// Interactive rendering (prompt, markers) applies only when stdin is a
/// TTY. Non-TTY stdin keeps the legacy pipe-friendly behaviour (FR-154-12).
pub fn interactive() -> bool {
    io::stdin().is_terminal()
}

/// Build the prompt string (`> ` or `[name] > `), SGR-tinted when colour is
/// enabled. Callers print it with a `print!` and flush.
pub fn prompt(name: Option<&str>) -> String {
    let p = match name {
        Some(n) => format!("[{n}] > "),
        None => "> ".to_string(),
    };
    tint("32", &p)
}

/// Print the assistant block opener: terminate the pending prompt line,
/// one blank line, then the `● ` assistant prefix (REQ-207 FR-207-02; no
/// standalone `assistant` label line, FR-207-07; `* ` without a UTF-8 locale,
/// same fallback as the tool headers, REQ-200 OQ-1).
/// No-op when stdin is not a TTY (FR-154-12). The first `\n` ends the `> ` prompt line
/// (the line editor echoes Enter as a line break, but the prompt itself is
/// printed without a trailing newline); the second is the separator blank line.
pub fn assistant_begin() {
    if !interactive() {
        return;
    }
    println!(); // End the prompt line
    println!(); // Separator blank line
    let prefix = format!("{} ", oh_my_moda_agent::bullet_glyph());
    print!("{}", tint("36", &prefix)); // FR-207-02 assistant prefix
    io::stdout().flush().unwrap();
}

/// Print the assistant block closer: one trailing blank line (FR-154-01).
/// No-op when stdin is not a TTY (FR-154-12).
pub fn assistant_end() {
    if !interactive() {
        return;
    }
    println!();
}

/// Status-line (footer) text: permission mode, interrupt hint, agent count.
pub fn bottom_bar_text(permission_mode: PermissionMode, agent_count: usize) -> String {
    fixed_bottom_status(permission_mode, agent_count)
}

/// Current-mode label for the status line (FR-203-05; wording follows Claude Code).
/// Manual (CC `default`) shows no label.
pub fn mode_indicator(mode: PermissionMode) -> Option<&'static str> {
    match mode {
        PermissionMode::Manual => None,
        PermissionMode::Plan => Some("⏸ plan mode on"),
        PermissionMode::Accept | PermissionMode::AcceptEdits => Some("⏵⏵ accept edits on"),
        PermissionMode::Auto => Some("⏵⏵ auto mode on"),
        PermissionMode::BypassPermissions => Some("⏵⏵ bypass permissions on"),
        PermissionMode::DontAsk => Some("⏵⏵ don't ask on"),
    }
}

/// REQ-207 FR-207-04 / FR-207-12: the fixed bottom bar's single status line.
/// Kept as one line so it can sit at the very bottom of the screen.
/// Shift+Tab mode cycling is NOT supported in this batch (AC-203-07, OQ-4).
pub fn fixed_bottom_status(permission_mode: PermissionMode, agent_count: usize) -> String {
    let base = format!("esc to interrupt {agent_count} agents (Shift+Tab not supported)");
    match mode_indicator(permission_mode) {
        Some(label) => format!("{label} · {base}"),
        None => format!("⏵⏵ {base}"),
    }
}

/// REQ-207 FR-207-03 / FR-154-02: the input prompt shown inside the input box,
/// SGR-tinted green on a TTY. ASCII `> ` only (REQ-207 FR-207-10: no
/// customization). `name` optionally prefixes with `[name]`.
pub fn input_prompt(name: Option<&str>) -> String {
    let glyph = "> ";
    let p = match name {
        Some(n) => format!("[{n}] {glyph}"),
        None => glyph.to_string(),
    };
    tint("32", &p)
}

/// REQ-207 FR-207-04: the horizontal divider row above the input box, repeated
/// to the terminal width (min 20 cols per NFR-207-02).
pub fn fixed_bottom_divider() -> io::Result<()> {
    let cols = terminal_size().map(|(c, _)| c).unwrap_or(80).max(20);
    let divider = "─".repeat(cols as usize);
    println!("{divider}");
    io::stdout().flush()
}

/// REQ-207 FR-207-02 / FR-207-07: print the assistant block inside the dialogue
/// area: a blank line separator, then the `● ` prefix and answer, then a blank
/// line. No standalone `assistant` role-label line (FR-207-07). Matches the
/// structure emitted by [`assistant_begin`] + [`assistant_end`].
/// Non-TTY stdin keeps the legacy pipe-friendly behaviour: just the answer
/// (FR-154-12), no decoration.
pub fn assistant_block(text: &str) -> io::Result<()> {
    if !interactive() {
        println!("{text}");
        return Ok(());
    }
    println!(); // End the prompt line
    println!(); // Separator blank line
    let prefix = format!("{} ", oh_my_moda_agent::bullet_glyph());
    print!("{}", tint("36", &prefix)); // FR-207-02 assistant prefix
    println!("{}", text);
    println!();
    io::stdout().flush()
}

/// Print the input prompt and the status line on separate rows (REQ-249
/// FR-249-05). With a TTY stdout the footer sits on the row below the prompt
/// and the cursor is left after the prompt; otherwise the footer is printed
/// on its own row above the prompt (no cursor movement escapes).
/// No-op when stdin is not a TTY (FR-154-12).
pub fn prompt_and_footer(name: Option<&str>, permission_mode: PermissionMode, agent_count: usize) {
    if !interactive() {
        return;
    }
    let footer = bottom_bar_text(permission_mode, agent_count);
    let p = prompt(name);
    if io::stdout().is_terminal() {
        print!("{}", crate::welcome::prompt_with_footer(&p, &footer));
    } else {
        print!("{footer}\n{p}");
    }
    io::stdout().flush().unwrap();
}

/// Erase the footer row once a line has been submitted (the echoed newline
/// leaves the cursor on it). No-op unless both stdin and stdout are TTYs.
pub fn clear_footer() {
    if interactive() && io::stdout().is_terminal() {
        print!("{}", crate::welcome::CLEAR_FOOTER_ROW);
        io::stdout().flush().unwrap();
    }
}

/// Pre-type budget (NFR-154-04). Input is consumed line by line and never
/// accumulated, so the only unbounded allocation is a single line; this gate
/// caps any single line at [`PRETYPE_BUFFER_MAX`] bytes, truncating with a
/// one-time warning. (Canonical-mode ttys already cap a line at 4095 bytes;
/// this is the application-level backstop, e.g. for piped `--interactive`.)
#[derive(Debug, Default)]
pub struct PretypeGate {
    warned: bool,
}

impl PretypeGate {
    pub fn new() -> Self {
        Self { warned: false }
    }

    /// Truncate `line` to [`PRETYPE_BUFFER_MAX`] bytes if it exceeds the
    /// budget, warning once. UTF-8 boundaries are respected.
    pub fn admit(&mut self, line: &mut String) {
        if line.len() <= PRETYPE_BUFFER_MAX {
            return;
        }
        let mut cut = PRETYPE_BUFFER_MAX;
        while cut > 0 && !line.is_char_boundary(cut) {
            cut -= 1;
        }
        line.truncate(cut);
        if !self.warned {
            self.warned = true;
            eprintln!(
                "ommd: warning: input line exceeded {PRETYPE_BUFFER_MAX} bytes; truncated"
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn assistant_marker_is_literal_and_greppable() {
        assert_eq!(ASSISTANT_MARKER, "assistant");
        assert!(ASSISTANT_MARKER.bytes().all(|b| b.is_ascii_graphic()));
    }

    #[test]
    fn prompt_plain_and_named() {
        // Tests run with stdout not a TTY, so colour is off: exact strings.
        assert_eq!(prompt(None), "> ");
        assert_eq!(prompt(Some("sess")), "[sess] > ");
    }

    #[test]
    fn pretype_gate_allows_under_budget() {
        let mut g = PretypeGate::new();
        let mut s = "abc\n".to_string();
        g.admit(&mut s);
        assert_eq!(s, "abc\n");
    }

    #[test]
    fn pretype_gate_truncates_over_budget() {
        let mut g = PretypeGate::new();
        let mut s = "a".repeat(PRETYPE_BUFFER_MAX + 10);
        g.admit(&mut s);
        assert_eq!(s.len(), PRETYPE_BUFFER_MAX);
        // Gate keeps working after a truncation (warned only once).
        let mut s2 = "b".repeat(PRETYPE_BUFFER_MAX + 10);
        g.admit(&mut s2);
        assert_eq!(s2.len(), PRETYPE_BUFFER_MAX);
    }

    #[test]
    fn pretype_gate_respects_utf8_boundaries() {
        let mut g = PretypeGate::new();
        // '好' is 3 bytes; PRETYPE_BUFFER_MAX % 3 != 0, and the filler is
        // ASCII so the cut lands on a multi-byte boundary.
        let fill = "a".repeat(PRETYPE_BUFFER_MAX - 1);
        let mut s = format!("{fill}好\n");
        g.admit(&mut s);
        assert!(s.len() <= PRETYPE_BUFFER_MAX);
        assert!(s.is_char_boundary(s.len()));
        assert!(s.ends_with('a'));
    }

    #[test]
    fn pretype_gate_passes_small_lines_through() {
        let mut g = PretypeGate::new();
        let mut s = "2+3=?\n".to_string();
        g.admit(&mut s);
        assert_eq!(s, "2+3=?\n");
    }
}
