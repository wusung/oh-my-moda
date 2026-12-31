//! SA-154: interactive-mode rendering.
//!
//! Single module for every rendering addition to the interactive session
//! (REQ-154). No TUI framework; plain text plus optional ANSI SGR.
//!
//! Behaviour contract:
//! - Submitted messages are printed by `crate::dialogue` (REQ-315 FR-315-02).
//!   On a TTY the input is read key by key (REQ-285 FR-285-01, replacing the D-018 cooked mode):
//!   the bottom bar echoes and edits the line itself (`bottom_bar::edit`), so typed characters
//!   appear per keystroke before Enter and Backspace removes one character. Typed-ahead bytes stay
//!   in `stdin_gate` pending and are replayed into the input row; they are never printed twice
//!   (FR-154-04/05). Where the terminal is too small for the bottom bar, input stays line-based
//!   (REQ-285 FR-285-01 exception). Non-TTY stdin: no prompt, no echo, assistant text only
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
use oh_my_moda_config::settings::PermissionMode;

/// Literal, greppable assistant marker line (OQ-1).
pub const ASSISTANT_MARKER: &str = "assistant";

/// Left indent of the mode line (REQ-315 FR-315-10).
pub(crate) const MODE_INDENT: &str = "  ";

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

pub(crate) fn tint(code: &str, s: &str) -> String {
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

/// Print the assistant block opener: terminate the pending prompt line,
/// one blank line, then the `● ` assistant prefix (REQ-207 FR-207-02; no
/// standalone `assistant` label line, FR-207-07; `* ` without a UTF-8 locale,
/// same fallback as the tool headers, REQ-200 OQ-1).
/// No-op when stdin is not a TTY (FR-154-12). The first `\n` ends the `> ` prompt line
/// (kernel echo leaves the cursor at line start, but the prompt itself is
/// printed without a trailing newline); the second is the separator blank line.
pub fn assistant_begin() {
    if !interactive() {
        return;
    }
    end_prompt_line();
    println!(); // Separator blank line
    let prefix = format!("{} ", oh_my_moda_agent::bullet_glyph());
    print!("{prefix}"); // FR-207-02 assistant prefix, default colour (REQ-315 FR-315-01)
    oh_my_moda_out::ignore_broken_pipe(io::stdout().flush()).unwrap();
}

/// End the prompt line; with the fixed bottom bar (SA-210) the cursor is
/// already at the start of a line in the dialogue area.
fn end_prompt_line() {
    if !crate::bottom_bar::active() {
        println!();
    }
}

/// Print the assistant block closer: one trailing blank line (FR-154-01).
/// No-op when stdin is not a TTY (FR-154-12).
pub fn assistant_end() {
    if !interactive() {
        return;
    }
    println!();
}

/// Status-line (footer) text while waiting for input.
pub fn bottom_bar_text(permission_mode: PermissionMode, agent_count: usize) -> String {
    fixed_bottom_status(permission_mode, agent_count, false)
}

/// Current-mode label for the status line (FR-203-05; wording follows Claude Code).
pub fn mode_indicator(mode: PermissionMode) -> &'static str {
    match mode {
        PermissionMode::Manual => "⏸ manual mode on",
        PermissionMode::Plan => "⏸ plan mode on",
        PermissionMode::Accept | PermissionMode::AcceptEdits => "⏵⏵ accept edits on",
        PermissionMode::Auto => "⏵⏵ auto mode on",
        PermissionMode::BypassPermissions => "⏵⏵ bypass permissions on",
        PermissionMode::DontAsk => "⏵⏵ don't ask on",
    }
}

/// REQ-315 FR-315-10: the fixed bottom bar's mode line, always one line.
/// Format: `  {label} (shift+tab to cycle)[ · esc to interrupt][ · {N} agents]`;
/// the interrupt hint only while `working`, the count only above zero.
/// `scripts/py/ommd_screen.py` recognises the bar by this text.
pub fn fixed_bottom_status(permission_mode: PermissionMode, agent_count: usize, working: bool) -> String {
    let hint = if working { " · esc to interrupt" } else { "" };
    let agents = match agent_count {
        0 => String::new(),
        1 => " · 1 agent".to_string(),
        n => format!(" · {n} agents"),
    };
    format!("{MODE_INDENT}{} (shift+tab to cycle){hint}{agents}", mode_indicator(permission_mode))
}

/// REQ-207 FR-207-03: the input prompt shown inside the input box, in the
/// default colour (REQ-315 FR-315-03; the bottom bar mutes it while working).
/// The session name is not part of the prompt; it sits on the top divider
/// (FR-207-15, `bottom_bar::show_prompt`).
pub fn input_prompt() -> String {
    "❯ ".to_string()
}

/// REQ-207 FR-207-02 / FR-207-07: print the assistant block inside the dialogue
/// area: a blank line separator, then the `● ` prefix and answer, then a blank
/// line. No standalone `assistant` role-label line (FR-207-07). Matches the
/// structure emitted by [`assistant_begin`] + [`assistant_end`].
/// Non-TTY stdin keeps the legacy pipe-friendly behaviour: just the answer
/// (FR-154-12), no decoration.
/// Terminal control sequences in `text` are removed when stdout is a terminal (D-181).
pub fn assistant_block(text: &str) -> io::Result<()> {
    if !interactive() {
        println!("{}", oh_my_moda_agent::terminal_text::for_stdout(text));
        return Ok(());
    }
    if oh_my_moda_agent::live_reply::take_shown(text) {
        return Ok(()); // FR-315-07: already on screen
    }
    end_prompt_line();
    println!("\n{}\n", assistant_reply(text)); // blank line before and after
    oh_my_moda_out::ignore_broken_pipe(io::stdout().flush())
}

/// The `● ` prefix and the answer with its markdown converted (REQ-315
/// FR-315-06). Also registered as the agent's renderer for text before a tool
/// call, so both exits look the same.
pub fn assistant_reply(text: &str) -> String {
    let mut stream = crate::markdown::MarkdownStream::for_stdout();
    let mut rows = stream.push(text);
    rows.extend(stream.finish());
    let prefix = format!("{} ", oh_my_moda_agent::bullet_glyph());
    format!("{prefix}{}", rows.join("\n")) // FR-207-02 assistant prefix, default colour (REQ-315 FR-315-01)
}

/// Print the input prompt and the status line on separate rows (REQ-249
/// FR-249-05). With a TTY stdout the footer sits on the row below the prompt
/// and the cursor is left after the prompt; otherwise the footer is printed
/// on its own row above the prompt (no cursor movement escapes).
/// No-op when stdin is not a TTY (FR-154-12).
pub fn prompt_and_footer(permission_mode: PermissionMode, agent_count: usize) {
    if !interactive() {
        return;
    }
    let footer = bottom_bar_text(permission_mode, agent_count);
    let p = input_prompt();
    if io::stdout().is_terminal() {
        print!("{}", crate::welcome::prompt_with_footer(&p, &footer));
    } else {
        print!("{footer}\n{p}");
    }
    oh_my_moda_out::ignore_broken_pipe(io::stdout().flush()).unwrap();
}

/// Erase the footer row once a line has been submitted (the echoed newline
/// leaves the cursor on it). No-op unless both stdin and stdout are TTYs.
pub fn clear_footer() {
    if interactive() && io::stdout().is_terminal() {
        print!("{}", crate::welcome::CLEAR_FOOTER_ROW);
        oh_my_moda_out::ignore_broken_pipe(io::stdout().flush()).unwrap();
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
    fn prompt_is_only_the_symbol() {
        // Tests run with stdout not a TTY, so colour is off: exact strings.
        assert_eq!(input_prompt(), "❯ ");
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
