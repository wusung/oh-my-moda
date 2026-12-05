//! SA-154: interactive-mode rendering.
//!
//! Single module for every rendering addition to the interactive session
//! (REQ-154). No TUI framework; plain text plus optional ANSI SGR.
//!
//! Behaviour contract:
//! - User echo keeps the `> ` prefix (OQ-1 / FR-154-02). When stdin is a TTY
//!   the terminal is put into no-ECHO mode for the whole session and every
//!   submitted line is echoed exactly once by [`echo_input_line`], after the
//!   prompt. Pre-typed lines therefore never echo before the prompt and are
//!   never echoed twice (FR-154-04/05). Non-TTY stdin: no prompt, no echo,
//!   assistant text only (FR-154-12).
//! - Assistant answers are wrapped in a blank line, a literal `assistant`
//!   marker line, the answer, and a trailing blank line (FR-154-01/02).
//!   The marker is a fixed, greppable ASCII string.
//! - Colours are emitted only when stdout is a TTY AND `NO_COLOR` is unset
//!   or empty (NFR-154-02). The marker text itself is never altered by
//!   colouring beyond surrounding SGR codes.
//! - Pre-typed input is capped at [`PRETYPE_BUFFER_MAX`] bytes; excess is
//!   truncated with a one-line warning (NFR-154-04).

use std::io::{self, IsTerminal, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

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

/// Interactive rendering (prompt, markers, manual echo) applies only when
/// stdin is a TTY. Non-TTY stdin keeps the legacy pipe-friendly behaviour
/// (FR-154-12).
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

/// Print the assistant block opener: one blank line, then the marker line
/// (FR-154-01/02). No-op when stdin is not a TTY (FR-154-12).
pub fn assistant_begin() {
    if !interactive() {
        return;
    }
    println!();
    println!("{}", tint("36", ASSISTANT_MARKER));
}

/// Print the assistant block closer: one trailing blank line (FR-154-01).
/// No-op when stdin is not a TTY (FR-154-12).
pub fn assistant_end() {
    if !interactive() {
        return;
    }
    println!();
}

/// Echo a submitted input line exactly once, immediately after the prompt
/// was printed (FR-154-04/05). The line keeps its trailing newline. No-op
/// when stdin is not a TTY. Callers that run before/after the interactive
/// loop (e.g. the session picker) should check [`stdin_echo_suspended`]
/// first and call this only then.
pub fn echo_input_line(line: &str) {
    if !interactive() {
        return;
    }
    print!("{line}");
    let _ = io::stdout().flush();
}

/// True when stdin is a TTY whose ECHO flag is currently cleared (set by
/// [`EchoGuard::suspend`]). Secondary input paths (session picker, permission
/// prompt) use this to decide whether they must echo the line themselves.
pub fn stdin_echo_suspended() -> bool {
    if !interactive() {
        return false;
    }
    let mut t: libc::termios = unsafe { std::mem::zeroed() };
    let rc = unsafe { libc::tcgetattr(libc::STDIN_FILENO, &mut t) };
    rc == 0 && (t.c_lflag & libc::ECHO) == 0
}

/// termios saved by the (at most one) active guard, for the atexit backstop.
static SAVED_TERMIOS: Mutex<Option<libc::termios>> = Mutex::new(None);
static SUSPENDED: AtomicBool = AtomicBool::new(false);
static ATEXIT_REGISTERED: AtomicBool = AtomicBool::new(false);

/// True while an [`EchoGuard`] has disabled ECHO on stdin.
pub fn echo_suspended() -> bool {
    SUSPENDED.load(Ordering::Relaxed)
}

/// Backstop for paths that leave the process without dropping the guard
/// (e.g. `std::process::exit`): restore ECHO so the user's shell is not
/// left in no-echo mode.
extern "C" fn restore_echo_on_exit() {
    if let Ok(mut saved) = SAVED_TERMIOS.lock() {
        if let Some(t) = saved.take() {
            unsafe {
                libc::tcsetattr(libc::STDIN_FILENO, libc::TCSANOW, &t);
            }
        }
    }
}

/// RAII guard that removes the terminal ECHO flag on stdin (leaving ICANON
/// and ISIG untouched, so `^C` still raises SIGINT and canonical line
/// editing keeps working; only echo is suppressed). Dropping restores the
/// original termios. A signal handler for SIGINT/SIGTERM/SIGHUP and an
/// `atexit` hook re-enable ECHO on exit paths that bypass Drop, so the
/// user's shell is not left in no-echo mode.
pub struct EchoGuard {
    saved: Option<libc::termios>,
}

impl EchoGuard {
    /// Suspend ECHO on stdin if it is a terminal. On any failure the guard
    /// is inert (kernel echo stays on) and a warning is printed.
    pub fn suspend() -> Self {
        let mut saved: libc::termios = unsafe { std::mem::zeroed() };
        let rc = unsafe { libc::tcgetattr(libc::STDIN_FILENO, &mut saved) };
        if rc != 0 {
            return Self { saved: None };
        }
        let mut raw = saved;
        raw.c_lflag &= !libc::ECHO;
        let rc = unsafe { libc::tcsetattr(libc::STDIN_FILENO, libc::TCSANOW, &raw) };
        if rc != 0 {
            eprintln!("ommd: warning: could not disable terminal echo; input may echo twice");
            return Self { saved: None };
        }
        install_signal_handlers();
        if let Ok(mut saved_slot) = SAVED_TERMIOS.lock() {
            *saved_slot = Some(saved);
        }
        if !ATEXIT_REGISTERED.swap(true, Ordering::SeqCst) {
            unsafe {
                libc::atexit(restore_echo_on_exit);
            }
        }
        SUSPENDED.store(true, Ordering::Relaxed);
        Self { saved: Some(saved) }
    }

}

impl Drop for EchoGuard {
    fn drop(&mut self) {
        if let Some(saved) = self.saved.take() {
            unsafe {
                libc::tcsetattr(libc::STDIN_FILENO, libc::TCSANOW, &saved);
            }
            if let Ok(mut slot) = SAVED_TERMIOS.lock() {
                *slot = None;
            }
            SUSPENDED.store(false, Ordering::Relaxed);
        }
    }
}

extern "C" fn restore_echo_and_die(sig: libc::c_int) {
    // Re-enable ECHO so the parent shell is not left in no-echo mode, then
    // exit with the conventional 128+sig code. Only async-signal-safe calls.
    unsafe {
        let mut t: libc::termios = std::mem::zeroed();
        if libc::tcgetattr(libc::STDIN_FILENO, &mut t) == 0 {
            t.c_lflag |= libc::ECHO;
            libc::tcsetattr(libc::STDIN_FILENO, libc::TCSANOW, &t);
        }
        libc::_exit(128 + sig);
    }
}

fn install_signal_handlers() {
    unsafe {
        libc::signal(libc::SIGINT, restore_echo_and_die as libc::sighandler_t);
        libc::signal(libc::SIGTERM, restore_echo_and_die as libc::sighandler_t);
        libc::signal(libc::SIGHUP, restore_echo_and_die as libc::sighandler_t);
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
