//! 模型請求重試提示的顯示（REQ-168 FR-168-23；D-106）。
//!
//! 互動模式的工作中進度列存在時，提示接在該列之後並倒數；其他情況（`-p`、非 TTY、
//! 進度列以外的模型呼叫）在 stderr 印一行。本檔不寫 stdout；stream-json 的事件見 `retry_event`。

use oh_my_moda_model::retry::{self, RetryNotice};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, PoisonError};
use std::time::Instant;

static PROGRESS_LINES: AtomicUsize = AtomicUsize::new(0);
/// 進度列上的提示與等待結束時間。
static WAITING: Mutex<Option<(RetryNotice, Instant)>> = Mutex::new(None);

/// 登記重試提示的顯示；程序啟動時呼叫一次。
pub fn install() {
    retry::set_notifier(show);
    retry::set_recovery_notifier(recover);
}

/// 子代理重試成功後送出恢復事件，並重設 `retried` 旗標，以便後續重試可再發出恢復。
/// 僅在確實有過重試（`retried == true`）時才送，避免首次就成功時誤送。
fn recover(_notice: &RetryNotice) {
    if let Some(ctx) = crate::retry_event::subagent_ctx() {
        if ctx.retried.load(Ordering::Relaxed) {
            crate::retry_event::emit_subagent_recovered(&ctx);
            ctx.retried.store(false, Ordering::Relaxed);
        }
    }
}

fn show(notice: &RetryNotice) {
    crate::retry_event::emit(notice);
    // D-111：子代理重試時送出 `tool_progress`（含 `subagent_retry`）。
    if let Some(ctx) = crate::retry_event::subagent_ctx() {
        crate::retry_event::emit_subagent_retry(notice, &ctx);
    }
    if PROGRESS_LINES.load(Ordering::SeqCst) == 0 {
        oh_my_moda_config::terminal_output::print(|| eprintln!("ommd: {}", notice.line(notice.delay)));
        return;
    }
    set_waiting(Some((notice.clone(), Instant::now() + notice.delay)));
}

fn set_waiting(value: Option<(RetryNotice, Instant)>) {
    *WAITING.lock().unwrap_or_else(PoisonError::into_inner) = value;
}

/// 進度列的重試提示；沒有在等待時為空字串。
pub(crate) fn progress_suffix() -> String {
    let waiting = WAITING.lock().unwrap_or_else(PoisonError::into_inner);
    let Some((notice, until)) = waiting.as_ref() else { return String::new() };
    match until.checked_duration_since(Instant::now()) {
        Some(remaining) if !remaining.is_zero() => format!(" · {}", notice.line(remaining)),
        _ => String::new(),
    }
}

/// 一條顯示中的進度列；開始與結束時清掉提示，被中斷的等待不會殘留到下一回合。
pub(crate) struct ProgressLine(());

impl ProgressLine {
    pub(crate) fn show() -> Self {
        if PROGRESS_LINES.fetch_add(1, Ordering::SeqCst) == 0 {
            set_waiting(None);
        }
        Self(())
    }
}

impl Drop for ProgressLine {
    fn drop(&mut self) {
        if PROGRESS_LINES.fetch_sub(1, Ordering::SeqCst) == 1 {
            set_waiting(None);
        }
    }
}

#[cfg(test)]
mod tests;
