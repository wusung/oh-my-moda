//! 終端縮放後恢復底部區（REQ-207 FR-207-14，D-252）。
//!
//! 每次重繪記下當時的大小與收到的縮放次數，之後任何一項不同就整個重畫。只比大小不夠：兩次檢查之間
//! 縮小又放回原來的大小時，終端已刪掉游標下方的列並取消捲動區域。
//!
//! 縮放停下來才重畫（[`settled`]）：底部區以絕對位置畫出，送達終端時大小若又變了，內容會落在別的列，
//! 蓋掉對話或留下殘影，之後無法得知該清哪些列。等待期間：
//! - 閒置時不動畫面；
//! - 回合中隨時可能印出內容，先把底部區收起（[`Bar::hide`]），只用對話區游標的相對位置，不受大小影響。
//!
//! 放不下時改為逐行輸出，放得下時要先收回逐行輸出畫在畫面上的草稿，底部區才不會與它重複：
//! - 回合中由監看執行緒呼叫 [`Bar::give_up`]、[`resume_turn`]，詢問期間由詢問的等待迴圈呼叫
//!   [`tick_prompt`]；
//! - 閒置時由等待輸入的迴圈呼叫 [`leave_lines`]，再回到主迴圈開頭重新顯示提示框。

use super::{bar, emit, layout, legacy, space_available, term, Bar, ACTIVE, BUSY};
use crate::input_queue;
use oh_my_moda_config::terminal_output;
use oh_my_moda_ui::{progress_line, stdin_gate};
use std::sync::atomic::Ordering;
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

/// 從游標清到畫面底部，游標不動。分成兩段：游標在左上角時，tmux 會把 ED 清掉的整個畫面
/// 存進捲動紀錄（scroll-on-clear）。
pub(super) const CLEAR_BELOW: &str = "\x1b[0m\x1b7\x1b[K\x1b[B\x1b[J\x1b8";

/// 多久沒有再縮放才算停下來；比等待迴圈的一個週期（100 ms）短，停下後最多多等一個週期。
const SETTLE: Duration = Duration::from_millis(50);

/// 終端大小與縮放次數，以及第一次看到它們的時間。
type Seen = (Option<(u16, u16)>, u64, Instant);
static SEEN: Mutex<Option<Seen>> = Mutex::new(None);

/// 終端縮放是否已停下來。由等待輸入的迴圈每個週期呼叫。
pub(super) fn settled() -> bool {
    let (size, resizes, now) = (term::size(), term::resizes(), Instant::now());
    let mut seen = SEEN.lock().unwrap_or_else(PoisonError::into_inner);
    match *seen {
        Some((s, r, at)) if (s, r) == (size, resizes) => now.duration_since(at) >= SETTLE,
        _ => {
            *seen = Some((size, resizes, now));
            false
        }
    }
}

/// 顯示提示框之前呼叫：正在縮放時先等它停下來，最多半秒。
pub(super) fn wait_settled() {
    let start = Instant::now();
    while start.elapsed() < Duration::from_millis(500) {
        let shown = term::INSTALLED.load(Ordering::SeqCst) || term::HIDDEN.load(Ordering::SeqCst);
        if !shown || !bar().resized() || settled() {
            return;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// 逐行輸出時：終端已放得下底部區，而且縮放已停下來。
pub fn can_return() -> bool {
    space_available() == Some(true) && settled()
}

/// 等待輸入的逐行提示框。
pub(super) struct Lines {
    /// 讀到輸入後要補印的模式列。
    pub status: String,
    /// 印出時分隔線的欄數。
    pub cols: usize,
}

impl Bar {
    /// 上次重繪之後終端縮放過。
    pub(super) fn resized(&self) -> bool {
        term::resizes() != self.resizes || term::size() != Some(self.size)
    }

    /// 放不下底部區：移除後改為逐行輸出。
    pub(super) fn give_up(&mut self, size: Option<(u16, u16)>) {
        self.release(size);
        ACTIVE.store(false, Ordering::SeqCst);
        emit(&std::mem::take(&mut self.dialogue));
        // 草稿改交給逐行輸出：拿掉游標標記。
        stdin_gate::rewrite_typed(super::edit::Editor::line_draft);
        if BUSY.load(Ordering::SeqCst) {
            if !self.content.asking {
                // 已鍵入的字改留在對話區；之後的字由終端回顯（`sync_echo`）。
                emit(&self.content.input.text);
            }
            self.echoed_at = terminal_output::count();
        }
    }

    /// 其他程式要在對話區印出內容之前：收起暫時區；縮放過就連同位置不對的底部區一起收起。
    pub(super) fn step_aside(&mut self) {
        if term::INSTALLED.load(Ordering::SeqCst) && !term::AT_INPUT.load(Ordering::SeqCst) && self.resized() {
            self.hide();
        } else {
            let out = self.erase_preview();
            emit(&out);
        }
    }

    /// 游標在對話區時收起底部區與暫時區，下次重繪再裝回。
    fn hide(&mut self) {
        term::HIDDEN.store(true, Ordering::SeqCst); // 先設定：任何時刻結束都要還原終端
        if term::INSTALLED.swap(false, Ordering::SeqCst) {
            emit(&self.detach(self.size, false));
        }
        self.drawn = None;
        self.shown.clear();
    }

    /// 回合中正在縮放時收起底部區並回傳 `true`；停下來之後回傳 `false`，由呼叫端重繪。
    /// 已放不下時不等：之後打的行要照逐行輸出處理，不能再排入佇列。
    pub(super) fn hide_while_resizing(&mut self) -> bool {
        let wait = !term::resumed() && self.resized() && space_available() == Some(true) && !settled();
        if wait {
            self.hide();
        }
        wait
    }

    /// 等待輸入中放不下底部區：改印逐行提示框。
    pub(super) fn fall_back(&mut self) {
        term::set_echo(true); // SA-303 A.6：改為逐行輸入，終端須回顯
        let cols = legacy::print_prompt(&format!("{}{}", self.content.label, self.content.input.text));
        self.lines = Some(Lines { status: self.content.mode.clone(), cols });
    }

    /// 回合中重新啟用底部區。
    fn take_over(&mut self) {
        ACTIVE.store(true, Ordering::SeqCst);
        self.content.draw_caret = true;
        self.content.progress = crate::turn_status::progress_line();
        self.load_input();
        self.load_live();
        self.paint();
    }
}

/// 終端把 `text` 顯示成幾列。
fn rows(text: &str, cols: u16) -> usize {
    text.split('\n').map(|line| layout::wrapped_rows(line, cols.max(1) as usize)).sum()
}

/// 游標往上 `up` 列，清掉那一列起的所有內容。
fn clear_from(up: usize) -> String {
    let up = if up > 0 { format!("\x1b[{up}A") } else { String::new() };
    format!("\r{up}{CLEAR_BELOW}")
}

/// 測試用：設定 `OMMD_TEST_FALL_BACK_DIR` 時，在切換途中建立檔案 `at`，等 `<at>.go` 出現才繼續（最多 10 秒）。
/// 只在 debug_assertions 建置有效，不進入出版執行檔。
pub(super) fn test_stop(at: &str) {
    #[cfg(debug_assertions)]
    if let Some(dir) = std::env::var_os("OMMD_TEST_FALL_BACK_DIR").map(std::path::PathBuf::from) {
        let _ = std::fs::write(dir.join(at), "");
        let (go, start) = (dir.join(format!("{at}.go")), Instant::now());
        while !go.exists() && start.elapsed() < Duration::from_secs(10) {
            std::thread::sleep(Duration::from_millis(5));
        }
    }
    #[cfg(not(debug_assertions))]
    let _ = at;
}

/// 回合中終端已放得下底部區：收回終端回顯的草稿後恢復。呼叫端持有 stdin 鎖，而且沒有詢問在等待。
pub(super) fn resume_turn() {
    let Some((cols, _)) = term::size() else { return };
    term::set_echo(false); // 先關閉回顯，之後打的字才不會落在對話區
    oh_my_moda_agent::set_model_progress_in_ui(true);
    progress_line::erase(); // 逐行輸出的等待動畫；進度改由進度列顯示
    let typed = stdin_gate::peek_pending();
    let draft = String::from_utf8_lossy(typed.rsplit(|b| *b == b'\n').next().unwrap_or_default()).into_owned();
    input_queue::absorb_lines();
    let mut b = bar();
    // 草稿之後又印過別的內容，或含控制字元時，不確定它佔幾列：只清游標所在的列。
    let sure = b.echoed_at == terminal_output::count() && !draft.contains(char::is_control);
    let up = if sure { rows(&draft, cols) - 1 } else { 0 };
    emit(&format!("{}\x1b[?25l", clear_from(up)));
    b.take_over();
}

/// 詢問等待按鍵期間定期呼叫（`stdin_gate::set_prompt_idle`）：只處理縮放。游標停在詢問的答案處，其上的內容不動。
pub(super) fn tick_prompt() {
    if !BUSY.load(Ordering::SeqCst) || term::resumed() {
        return;
    }
    let grown = !ACTIVE.load(Ordering::SeqCst) && can_return();
    if grown && bar().paused {
        oh_my_moda_agent::set_model_progress_in_ui(true);
        input_queue::absorb_lines();
    }
    let mut b = bar();
    if !b.paused {
        return; // 詢問尚未顯示或剛結束
    }
    if grown {
        b.take_over();
    } else if ACTIVE.load(Ordering::SeqCst) && b.resized() && !b.hide_while_resizing() {
        b.paint();
    }
}

/// 閒置中終端已放得下底部區：清掉等待輸入的逐行提示框。打到一半的字須已放回 `stdin_gate`。
pub fn leave_lines() {
    let above = crate::statusline::rows_above_prompt();
    let mut b = bar();
    let (Some(lines), Some((cols, _))) = (b.lines.take(), term::size()) else { return };
    b.load_input();
    // 提示框由上到下：狀態列（有設定才印）、兩列空白、分隔線、輸入列。
    let input = rows(&format!("{}{}", b.content.label, b.content.input.text), cols);
    let divider = lines.cols.div_ceil(cols.max(1) as usize);
    emit(&clear_from(input - 1 + divider + 2 + above));
}

#[cfg(test)]
mod tests;
