//! 即時回覆與底部區的協調（REQ-315 FR-315-07）。
//!
//! 已確定的列寫進對話區；未確定的部分是底部區最上方的幾列，在捲動區域之外，不會進入捲動紀錄。
//! 兩者在同一次輸出更新：先縮小底部區，再把確定的列寫到讓出的位置。

use super::{active, bar, emit, term, Bar, BUSY};
use crate::live_reply;
use oh_my_moda_config::terminal_output;
use std::sync::atomic::Ordering;

impl Bar {
    /// 取得要顯示的回覆，供接著的 [`Bar::paint`] 使用。
    pub(super) fn load_live(&mut self) {
        let Some((cols, rows)) = term::size() else { return };
        let frame = live_reply::frame(cols as usize, super::layout::preview_rows(rows) + 1);
        self.queue_dialogue(frame.rows);
        self.content.preview = frame.preview;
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
}

/// 可以開始即時顯示一則回覆：回合進行中，而且底部區在使用。
pub(crate) fn can_show_live() -> bool {
    BUSY.load(Ordering::SeqCst) && active()
}

/// 清掉暫時區，並以 `rows` 取得最後要寫進對話區的列。持有底部區期間呼叫，監看器不會插入其他輸出。
pub(crate) fn finish_live(rows: impl FnOnce() -> String) {
    let mut b = bar();
    let rows = rows();
    let preview = !std::mem::take(&mut b.content.preview).is_empty();
    b.queue_dialogue(rows);
    if active() && BUSY.load(Ordering::SeqCst) && !b.paused && (preview || !b.dialogue.is_empty()) {
        b.paint();
    } else {
        emit(&std::mem::take(&mut b.dialogue));
    }
}
