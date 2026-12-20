//! REQ-207 FR-207-05 / FR-207-06: interactive "working" indicator and the
//! post-turn elapsed summary.
//!
//! - While the model is generating: `✻ Thinking… (<time> · ↓ <n>k tokens)`
//!   redrawn in place, `<time>` as `5s` / `2m 5s`, `<n>` as `2.1k`. The line is
//!   cleared when the generation returns (AC-207-05: the indicator disappears).
//! - After the user turn: `Completed in <time>` (same time format).
//!
//! Time is measured from [`begin_turn`] (the user's turn start), so tool turns
//! in between keep counting, as Claude Code does. `↓` counts output tokens
//! reported by the endpoint for the generations already finished in this turn.
//! Like the REQ-200 spinner this is a no-op unless rendering is enabled and
//! stdin/stdout are both TTYs, so `--print` / piped output is unchanged.

use std::io::{self, Write};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use oh_my_moda_model::traits::Generation;

use crate::tool_render::{interactive_tty, utf8_locale};

static TURN_STARTED: Mutex<Option<Instant>> = Mutex::new(None);
static TURN_OUTPUT_TOKENS: AtomicU64 = AtomicU64::new(0);

/// Mark the start of a user turn: resets the elapsed clock and token count.
pub fn begin_turn() {
    *TURN_STARTED.lock().unwrap_or_else(|e| e.into_inner()) = Some(Instant::now());
    TURN_OUTPUT_TOKENS.store(0, Ordering::Relaxed);
}

fn turn_started() -> Option<Instant> {
    *TURN_STARTED.lock().unwrap_or_else(|e| e.into_inner())
}

/// `<60s` → `5s`; otherwise `2m 5s` (REQ-207 已決格式).
pub fn format_duration(secs: u64) -> String {
    if secs >= 60 {
        format!("{}m {}s", secs / 60, secs % 60)
    } else {
        format!("{secs}s")
    }
}

/// Token count in thousands with one decimal: `2100` → `2.1k`.
pub fn format_tokens(tokens: u64) -> String {
    format!("{:.1}k", tokens as f64 / 1000.0)
}

/// The indicator text (no ANSI). ASCII fallback without a UTF-8 locale.
pub fn status_text(elapsed_secs: u64, tokens: u64, utf8: bool) -> String {
    let (time, toks) = (format_duration(elapsed_secs), format_tokens(tokens));
    if utf8 {
        format!("✻ Thinking… ({time} · ↓ {toks} tokens)")
    } else {
        format!("* Thinking... ({time} - v {toks} tokens)")
    }
}

/// The post-turn summary text (FR-207-06).
pub fn completed_text(elapsed: Duration) -> String {
    format!("Completed in {}", format_duration(elapsed.as_secs()))
}

/// Print `Completed in <time>` for the turn begun by [`begin_turn`] when on a
/// TTY. No-op off a TTY or when no turn was started.
pub fn print_completed() {
    if !interactive_tty() {
        return;
    }
    if let Some(start) = turn_started() {
        println!("{}", completed_text(start.elapsed()));
        println!();
        let _ = io::stdout().flush();
    }
}

/// In-place `✻ Thinking…` line shown while one model generation is pending.
pub(crate) struct ThinkingIndicator {
    stop: Arc<AtomicBool>,
    handle: Option<tokio::task::JoinHandle<()>>,
}

impl ThinkingIndicator {
    /// Start the indicator; `None` when disabled, off a TTY, or outside tokio.
    pub(crate) fn start(enabled: bool) -> Option<ThinkingIndicator> {
        if !enabled || !interactive_tty() {
            return None;
        }
        tokio::runtime::Handle::try_current().ok()?;
        let stop = Arc::new(AtomicBool::new(false));
        let stop_task = Arc::clone(&stop);
        let start = turn_started().unwrap_or_else(Instant::now);
        let handle = tokio::spawn(async move {
            let utf8 = utf8_locale();
            while !stop_task.load(Ordering::Relaxed) {
                let tokens = TURN_OUTPUT_TOKENS.load(Ordering::Relaxed);
                print!("\r\x1b[2K{}", status_text(start.elapsed().as_secs(), tokens, utf8));
                let _ = io::stdout().flush();
                tokio::time::sleep(Duration::from_millis(200)).await;
            }
            print!("\r\x1b[2K");
            let _ = io::stdout().flush();
        });
        Some(ThinkingIndicator { stop, handle: Some(handle) })
    }

    async fn stop(mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(handle) = self.handle.take() {
            let _ = handle.await;
        }
    }
}

impl Drop for ThinkingIndicator {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

/// Stop `indicator` (clearing its line) and add the generation's reported
/// output tokens to the turn total.
pub(crate) async fn finish(
    indicator: Option<ThinkingIndicator>,
    result: &Result<Generation, anyhow::Error>,
) {
    if let Some(indicator) = indicator {
        indicator.stop().await;
    }
    if let Ok(Generation { usage: Some(usage), .. }) = result {
        TURN_OUTPUT_TOKENS.fetch_add(usage.output_tokens, Ordering::Relaxed);
    }
}

#[cfg(test)]
mod tests;
