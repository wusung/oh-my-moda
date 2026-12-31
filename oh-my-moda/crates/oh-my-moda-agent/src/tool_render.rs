//! REQ-200: interactive tool-call rendering.
//!
//! Plain text plus optional ANSI, no TUI framework (REQ-154 route, NFR-200-04).
//! Everything in this module is a no-op unless the caller has enabled
//! `Agent::render_tool_events` (interactive sessions only) AND stdin/stdout
//! are both TTYs (NFR-200-02, OQ-1: `is_terminal()` on both, failure counts
//! as non-TTY). `--print` / `--output-format` paths never set the flag, so
//! their output is byte-identical to before (FR-200-07).
//!
//! UTF-8 detection is locale-based (LC_ALL > LC_CTYPE > LANG). When no
//! UTF-8 locale is found, the decorative glyphs degrade: `●`→`*`, `⎿`→`|`,
//! `…`→`...`, braille spinner→`-\\|/` (OQ-1).

mod file_preview;
mod header;
mod marker;
mod question;
mod replay;
mod result;
mod text;

use std::io::{self, IsTerminal};
use std::sync::Arc;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

pub(crate) use file_preview::FilePreview;
pub(crate) use header::{display_name, render_tool_call, truncate_chars};
pub(crate) use question::{render_outcome, render_question_summary};
pub use marker::{set_marker_repaint, set_user_echo, user_message_shown, user_echo};
pub(crate) use marker::turn;
pub use replay::{replay_assistant_text, replay_tool_call};
pub(crate) use result::{render_notice, render_refusal};

const ELLIPSIS_UTF8: &str = "…";
const ELLIPSIS_ASCII: &str = "...";
const SPINNER_UTF8: &[char] = &['⠋', '⠙', '⠹', '⠸', '⠼', '⠴', '⠦', '⠧', '⠇', '⠏'];
const SPINNER_ASCII: &[char] = &['-', '\\', '|', '/'];

/// True when both stdin and stdout are terminals. Any detection failure
/// falls back to `false` (treated as non-TTY, NFR-200-02).
pub(crate) fn interactive_tty() -> bool {
    io::stdin().is_terminal() && io::stdout().is_terminal()
}

/// Locale-based UTF-8 detection (OQ-1). Uses first-set-wins precedence: LC_ALL > LC_CTYPE > LANG.
/// No locale variable naming a UTF-8 encoding → treat the terminal as non-UTF-8.
fn utf8_locale() -> bool {
    for key in ["LC_ALL", "LC_CTYPE", "LANG"] {
        if let Ok(v) = std::env::var(key) {
            let v = v.to_ascii_lowercase();
            if v.contains("utf-8") || v.contains("utf8") {
                return true;
            } else {
                // Once we find a set variable that is not UTF-8, we stop (first-set-wins).
                return false;
            }
        }
    }
    false
}

/// Terminal column count via ioctl(TIOCGWINSZ) on unix (stdout, then stderr, where some
/// prompts are shown); fallbacks: `COLUMNS`, then 80.
pub(crate) fn terminal_width() -> usize {
    #[cfg(unix)]
    for fd in [libc::STDOUT_FILENO, libc::STDERR_FILENO] {
        unsafe {
            let mut ws: libc::winsize = std::mem::zeroed();
            if libc::ioctl(fd, libc::TIOCGWINSZ, &mut ws) == 0 && ws.ws_col > 0 {
                return ws.ws_col as usize;
            }
        }
    }
    if let Ok(v) = std::env::var("COLUMNS") {
        if let Ok(n) = v.trim().parse::<usize>() {
            if n > 0 {
                return n;
            }
        }
    }
    80
}

fn ellipsis() -> &'static str {
    if utf8_locale() {
        ELLIPSIS_UTF8
    } else {
        ELLIPSIS_ASCII
    }
}

/// Bullet glyph shared by tool headers (FR-200-01) and the interactive
/// assistant prefix (REQ-207 FR-207-02): `●`, or `*` without a UTF-8 locale
/// (OQ-1).
pub fn bullet_glyph() -> &'static str {
    if cached_utf8_locale() { "●" } else { "*" }
}

/// REQ-154 assistant block for intermediate model text (FR-200-03): blank
/// line, `● ` prefix and text, blank line. No standalone `assistant` label
/// line (REQ-207 FR-207-07／14). Same shape as render.rs.
pub(crate) fn render_assistant_text(text: &str) {
    if !interactive_tty() {
        return;
    }
    if crate::live_reply::take_shown(text) {
        marker::other_block();
        return;
    }
    if let Some(render) = ASSISTANT_RENDERER.get() {
        println!("\n{}\n", render(text));
        marker::other_block();
        return;
    }
    let text = crate::terminal_text::for_stdout(text); // D-181
    println!("\n{} {text}\n", bullet_glyph());
    marker::other_block();
}

/// Stop hook 的訊息：移除終端控制字元後顯示，後面空一行。
pub(crate) fn render_hook_note(text: &str) {
    println!("{}\n", crate::terminal_text::for_stdout(text));
    marker::other_block();
}

/// How the UI renders model text, prefix included (REQ-315: markdown). It must
/// remove terminal control sequences itself (D-181).
static ASSISTANT_RENDERER: OnceLock<fn(&str) -> String> = OnceLock::new();

/// Use the UI's renderer for intermediate model text as well, so both exits
/// look the same. Only the first call has an effect.
pub fn set_assistant_renderer(render: fn(&str) -> String) {
    let _ = ASSISTANT_RENDERER.set(render);
}

/// Format elapsed seconds: `<60s` → `3s`; `>=60` → `1m05s` (OQ-4).
pub(crate) fn format_elapsed(secs: u64) -> String {
    if secs >= 60 {
        format!("{}m{:02}s", secs / 60, secs % 60)
    } else {
        format!("{secs}s")
    }
}

/// Label of the spinner shown while waiting for the model.
pub(crate) const THINKING_LABEL: &str = "Thinking";
/// REQ-310 畫面：自動或手動壓縮進行中的 spinner 標籤（`Compacting conversation…`）。
pub(crate) const COMPACTING_LABEL: &str = "Compacting conversation";

/// The UI shows model progress elsewhere (SA-210: the fixed bottom bar's
/// progress row), so the inline spinners of [`shown_by_ui`] are not printed.
static MODEL_PROGRESS_IN_UI: AtomicBool = AtomicBool::new(false);

/// Labels whose progress the UI shows itself while it has a progress row.
fn shown_by_ui(label: &str) -> bool {
    label == THINKING_LABEL || label == COMPACTING_LABEL
}

/// Declare whether the UI currently shows model progress itself.
pub fn set_model_progress_in_ui(on: bool) {
    MODEL_PROGRESS_IN_UI.store(on, Ordering::Relaxed);
}

/// Spinner with elapsed seconds (FR-200-04, OQ-4: hand-rolled ANSI, ≤10 Hz,
/// 100 ms tick; UTF-8 braille frames, `-\|/` fallback). Clears its line on
/// drop/stop. Not printed off a TTY or when disabled. Silent while a prompt
/// waits for input (D-163, `oh_my_moda_ui::progress_line`).
pub(crate) struct Spinner {
    stop: Arc<AtomicBool>,
    handle: Option<tokio::task::JoinHandle<()>>,
    /// D-106：進度列存在期間，模型重試提示顯示在這一列。
    _retry_line: crate::retry_notice::ProgressLine,
}

impl Spinner {
    /// Start a spinner labelled `label` (e.g. `Thinking`, `Bash`). Returns
    /// `None` when disabled or when no tokio runtime is active.
    pub(crate) fn start(enabled: bool, label: &str) -> Option<Spinner> {
        if !enabled || !interactive_tty() {
            return None;
        }
        if shown_by_ui(label) && MODEL_PROGRESS_IN_UI.load(Ordering::Relaxed) {
            return None;
        }
        tokio::runtime::Handle::try_current().ok()?;
        let stop = Arc::new(AtomicBool::new(false));
        let stop_task = Arc::clone(&stop);
        let model = shown_by_ui(label);
        let label = label.to_string();
        let handle = tokio::spawn(async move {
            // Brief delay to avoid showing spinner for very fast operations
            tokio::time::sleep(Duration::from_millis(50)).await;
            if stop_task.load(Ordering::Relaxed) {
                return;
            }
            let utf8 = cached_utf8_locale();
            let frames: &[char] = if utf8 { SPINNER_UTF8 } else { SPINNER_ASCII };
            let start = Instant::now();
            let mut i = 0usize;
            loop {
                if stop_task.load(Ordering::Relaxed) {
                    break;
                }
                let elapsed = format_elapsed(start.elapsed().as_secs());
                let frame = frames[i % frames.len()];
                let retry = crate::retry_notice::progress_suffix();
                let text = format!("{frame} {label} ({elapsed}){retry}");
                // 超過一列時終端會換行，之後只清得掉最後一列。
                let text = header::truncate_columns(&text, terminal_width().saturating_sub(1));
                // The UI may take over mid-request (D-252: the terminal grew and the bar is back);
                // a retry notice still has no other place to show.
                if model && retry.is_empty() && MODEL_PROGRESS_IN_UI.load(Ordering::Relaxed) {
                    oh_my_moda_ui::progress_line::erase();
                } else {
                    oh_my_moda_ui::progress_line::draw(&stop_task, &text);
                }
                i = i.wrapping_add(1);
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
        });
        Some(Spinner {
            stop,
            handle: Some(handle),
            _retry_line: crate::retry_notice::ProgressLine::show(),
        })
    }

    /// Stop the spinner; its line has been cleared when this returns. Waiting
    /// for the task also lets a pending interrupt end the turn before the tool
    /// result is printed (`ExitPlanMode` blocks the turn while it asks).
    pub(crate) async fn stop(mut self) {
        let handle = self.handle.take();
        drop(self);
        if let Some(handle) = handle {
            let _ = handle.await;
        }
    }
}

impl Drop for Spinner {
    fn drop(&mut self) {
        // Set before erasing: the task never draws again once `erase` returns.
        self.stop.store(true, Ordering::SeqCst);
        oh_my_moda_ui::progress_line::erase();
    }
}

/// Cached version of utf8_locale() to avoid repeated computation in tight loops.
/// Returns the same value as utf8_locale() but caches the result.
pub(crate) fn cached_utf8_locale() -> bool {
    utf8_locale()
}

#[cfg(test)]
mod tests;
