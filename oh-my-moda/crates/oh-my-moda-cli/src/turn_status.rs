//! 回合的進度列與完成列（SA-210／REQ-207 FR-207-05、FR-207-06）。
//!
//! 回合＝使用者的一次送出：`/goal` 等自動接續的多次模型呼叫共用同一個起點與動詞，
//! 完成後只印一列。串流狀態來自 `oh_my_moda_agent::stream_status`。

mod format;
mod verbs;

use crate::{dialogue, render};
use oh_my_moda_agent::stream_status;
use oh_my_moda_ui::theme::Color;
use std::io::IsTerminal;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Instant;

static ROUND: Mutex<Option<Round>> = Mutex::new(None);

#[derive(Clone, Copy)]
struct Round {
    started: Instant,
    verb: &'static str,
}

fn current() -> MutexGuard<'static, Option<Round>> {
    ROUND.lock().unwrap_or_else(PoisonError::into_inner)
}

/// 使用者送出訊息：開始新的回合。
pub fn begin() {
    stream_status::reset();
    *current() = Some(Round { started: Instant::now(), verb: verbs::present() });
}

/// 目前的進度列；不在回合中為空字串。壓縮對話時改顯示壓縮已進行的時間（REQ-310 FR-310-26）。
pub(crate) fn progress_line() -> String {
    if let Some(elapsed) = stream_status::compacting_for() {
        return format::compacting(elapsed);
    }
    let Some(round) = *current() else { return String::new() };
    format::progress(round.started.elapsed(), round.verb, &stream_status::snapshot())
}

/// 回合正常完成：在對話區印一列耗時摘要。
/// 非終端或 `showTurnDuration: false` 時不印；中斷或失敗的回合不要呼叫。
pub fn complete() {
    let Some(round) = current().take() else { return };
    let elapsed = round.started.elapsed();
    let tty = render::interactive() && std::io::stdout().is_terminal();
    if tty && oh_my_moda_config::show_turn_duration::enabled() {
        let line = format::done(elapsed, verbs::past(), chrono::Local::now().time());
        println!("{}", dialogue::paint(Color::Muted, &line, dialogue::depth()));
        if crate::bottom_bar::active() {
            println!(); // 與下一則訊息分隔；逐行輸出的提示符前已有空白列，不再佔用小終端的空間
        }
    }
}

#[cfg(test)]
mod tests;
