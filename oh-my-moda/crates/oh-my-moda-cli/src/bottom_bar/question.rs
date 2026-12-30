//! 閒置時顯示在上分隔線之上的詢問（SA-336 批次 2b）：沙箱是否允許連到某台主機。
//!
//! 按鍵由呼叫端處理，這裡只負責畫面，並回報問題是否完整顯示：沒有完整顯示時不得接受回答。

use super::{bar, layout, INSTALLED};
use crate::dialogue::paint;
use oh_my_moda_ui::theme::{Color, ColorDepth};
use std::sync::atomic::Ordering;

const TOO_SMALL: &str = "Enlarge the terminal to answer the sandbox question";

/// （問題, 按鍵說明）。
pub(super) type Question = (String, String);

/// 更新詢問；`None` 移除。回傳畫面上是否完整顯示著 `question`。
pub fn set_question(question: Option<Question>) -> bool {
    let mut b = bar();
    if b.content.question != question {
        b.content.question = question;
        if INSTALLED.load(Ordering::SeqCst) && !b.paused {
            b.paint();
        }
    }
    b.drawn.as_ref().is_some_and(|drawn| drawn.asked)
}

/// 最多 `max` 列；第二個值表示是否完整顯示。放不下時不顯示部分的主機名稱，只提示放大終端。
pub(super) fn rows((question, keys): &Question, width: usize, max: usize, depth: ColorDepth) -> (Vec<String>, bool) {
    let room = width.saturating_sub(3).max(2);
    let mut lines = layout::wrap(question, room).0;
    lines.extend(layout::wrap(keys, room).0.iter().map(|line| paint(Color::Muted, line, depth)));
    if lines.len() > max {
        return (vec![layout::fit(TOO_SMALL, width)], false);
    }
    let last = lines.len() - 1;
    let edge = |i| if i == 0 { "╭ " } else if i == last { "╰ " } else { "│ " };
    (lines.iter().enumerate().map(|(i, line)| format!("{}{line}", edge(i))).collect(), true)
}

#[cfg(test)]
mod tests;
