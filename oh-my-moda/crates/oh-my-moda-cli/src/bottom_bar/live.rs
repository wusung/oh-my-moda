//! 即時回覆與底部區的協調（REQ-315 FR-315-07）。
//!
//! 已確定的列寫進對話區。未確定的部分（暫時區）從對話區的游標位置往下畫，畫完後游標回到起點，
//! 所以與之後確定的內容在同一個位置。畫之前先讓出足夠的列：有空間時只是移動游標，空間不足時只捲出
//! 上方已確定的內容，暫時區不會進入捲動紀錄。全部使用相對移動，不需要知道游標在哪一列。
//!
//! 一次更新的順序：清掉舊的暫時區、調整底部區、寫入已確定的列、畫新的暫時區。其他程式要印出內容時，
//! 游標必須在起點而且下方是空的：詢問開始與回合結束時先清掉，同時執行的輸出經過 [`print_above`]。

use super::{active, bar, emit, term, Bar, BAR, BUSY};
use crate::live_reply;
use oh_my_moda_config::terminal_output;
use std::sync::atomic::Ordering;
use std::sync::TryLockError;
use std::time::Duration;

impl Bar {
    /// 取得要顯示的回覆，供接著的 [`Bar::paint`] 使用。
    pub(super) fn load_live(&mut self) {
        let Some((cols, _)) = term::size() else { return };
        let frame = live_reply::frame(cols as usize);
        self.queue_dialogue(frame.rows);
        self.preview = frame.preview;
    }

    /// 沒有底部區時，只寫出已確定的列。
    pub(super) fn write_live(&mut self) {
        let rows = live_reply::take_rows();
        self.queue_dialogue(rows);
        emit(&std::mem::take(&mut self.dialogue));
    }

    fn queue_dialogue(&mut self, rows: String) {
        if !rows.is_empty() {
            terminal_output::note();
            self.dialogue.push_str(&rows);
        }
    }

    /// 清掉畫面上的暫時區；游標在起點，清完仍在起點。
    pub(super) fn erase_preview(&mut self) -> String {
        let rows = std::mem::take(&mut self.shown).len();
        if rows == 0 {
            return String::new();
        }
        format!("\x1b7\x1b[0m\x1b[K{}\x1b8", "\r\n\x1b[2K".repeat(rows - 1))
    }

    /// 從游標位置畫出暫時區，下方留一個空白列；游標回到起點。
    pub(super) fn draw_preview(&mut self, rows: Vec<String>) -> String {
        if rows.is_empty() {
            return String::new();
        }
        let below = rows.len(); // 其餘各列加上空白列
        let text = rows.join("\x1b[0m\r\n");
        self.shown = rows;
        format!("{}\x1b[{below}A\x1b7{text}\x1b[0m\x1b8", "\x1bD".repeat(below))
    }
}

/// 可以開始即時顯示一則回覆：回合進行中，而且底部區在使用。
pub(crate) fn can_show_live() -> bool {
    BUSY.load(Ordering::SeqCst) && active()
}

/// 清掉暫時區，並以 `rows` 取得最後要寫進對話區的列。持有底部區期間呼叫，監看器不會插入其他輸出。
pub(crate) fn finish_live(rows: impl FnOnce() -> String) {
    let mut b = bar();
    let rows = rows();
    b.preview.clear();
    b.queue_dialogue(rows);
    let resizing = active() && BUSY.load(Ordering::SeqCst) && b.hide_while_resizing();
    if active() && BUSY.load(Ordering::SeqCst) && !b.paused && !resizing && !(b.shown.is_empty() && b.dialogue.is_empty()) {
        b.paint();
    } else {
        emit(&std::mem::take(&mut b.dialogue));
    }
}

/// 收起暫時區後執行一次輸出，期間不重繪；下一個週期再畫在新的位置。
pub(super) fn print_above(write: &mut dyn FnMut()) {
    // 呼叫端可能正持有底部區（重繪途中的警告），不能無限等待。
    let mut held = None;
    for _ in 0..50 {
        match BAR.try_lock() {
            Ok(b) => held = Some(b),
            Err(TryLockError::Poisoned(e)) => held = Some(e.into_inner()),
            Err(TryLockError::WouldBlock) => {
                std::thread::sleep(Duration::from_millis(1));
                continue;
            }
        }
        break;
    }
    if let Some(b) = held.as_mut().filter(|_| !term::resumed()) {
        // 閒置等待輸入時游標在輸入列：先回到對話區再印，之後把游標放回輸入列（同 `note`）。
        if active() && term::AT_INPUT.load(Ordering::SeqCst) {
            b.leave_input();
            write();
            b.enter_input();
            b.paint();
            return;
        }
        b.step_aside();
    }
    // 工具的進度列與輸出在同一列，先清掉（D-247）。
    oh_my_moda_ui::progress_line::print_above(write);
}
