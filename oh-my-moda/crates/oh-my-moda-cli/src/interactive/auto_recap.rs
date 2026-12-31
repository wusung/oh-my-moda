//! REQ-092 自動 session recap（FR-092-01／02／04／06）。
//!
//! 觸發：最後回合完成 ≥3 分鐘、會話 ≥3 回合、`sessionRecap` 開啟、上次回合後尚未
//! 顯示過；終端機失焦後重新聚焦時顯示一行摘要（never twice in a row：顯示後要再
//! 完成一個回合才可能再顯示）。判定一律經 `commands::recap::should_show_auto_recap`。
//!
//! 焦點偵測：提示列等待輸入且已具資格時，開啟終端焦點回報（DECSET 1004，終端送
//! `ESC [ I`／`ESC [ O`），並暫時關閉 ICANON／ECHO 以即時讀到焦點事件（canonical
//! 模式要等 Enter 才交出位元組）。監看期間由 `line_edit` 代行行編輯（回顯、Backspace、
//! Enter），整行送出後存入 `stdin_gate` pending 交回一般讀行；貼上則原樣交回。
//! 非互動（`-p`）不經互動迴圈，永不顯示（FR-092-06）。

use crate::commands::recap::{self, should_show_auto_recap};
use oh_my_moda_agent::cli_session_store::SessionStore;
use oh_my_moda_agent::code_review::background::BackgroundReviews;
use super::background_review::ready;
use std::time::{Duration, Instant};
use uuid::Uuid;

/// 自動 recap 行的前綴（與手動 `/recap` 區分）。
pub(crate) const AUTO_RECAP_PREFIX: &str = "※ recap: ";

const ESC: u8 = 0x1b;

/// 自動 recap 的狀態（本程序內完成的回合數、最後回合時間、是否已顯示）。
pub(crate) struct AutoRecap {
    last_turn_at: Option<Instant>,
    turn_count: u32,
    recap_shown: bool,
}

impl AutoRecap {
    pub(crate) fn new() -> Self {
        Self { last_turn_at: None, turn_count: 0, recap_shown: false }
    }

    /// 記錄一次完成的助手回合；新回合後允許再顯示一次 recap。
    pub(crate) fn note_turn(&mut self) {
        self.last_turn_at = Some(Instant::now());
        self.turn_count = self.turn_count.saturating_add(1);
        self.recap_shown = false;
    }

    fn idle(&self) -> Duration {
        self.last_turn_at.map(|t| t.elapsed()).unwrap_or(Duration::ZERO)
    }

    /// 是否值得監看焦點：除閒置時間外的條件都已成立（閒置在重新聚焦時才判定）。
    pub(super) fn armed(&self, enabled: bool) -> bool {
        self.last_turn_at.is_some()
            && should_show_auto_recap(enabled, self.turn_count, Duration::MAX, self.recap_shown)
    }

    /// 失焦後重新聚焦：符合全部條件時標記已顯示並回傳 true。
    pub(super) fn on_focus_return(&mut self, enabled: bool) -> bool {
        let show = self.last_turn_at.is_some()
            && should_show_auto_recap(enabled, self.turn_count, self.idle(), self.recap_shown);
        if show {
            self.recap_shown = true;
        }
        show
    }
}

/// 終端焦點事件（DECSET 1004）。
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum FocusEvent {
    Gained,
    Lost,
}

/// 拆出焦點事件 `ESC [ I`／`ESC [ O`；其餘位元組原樣保留。
pub(crate) fn split_focus(bytes: &[u8]) -> (Vec<FocusEvent>, Vec<u8>) {
    let mut events = Vec::new();
    let mut rest = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == ESC && bytes.get(i + 1) == Some(&b'[') {
            match bytes.get(i + 2) {
                Some(b'I') => { events.push(FocusEvent::Gained); i += 3; continue; }
                Some(b'O') => { events.push(FocusEvent::Lost); i += 3; continue; }
                _ => {}
            }
        }
        rest.push(bytes[i]);
        i += 1;
    }
    (events, rest)
}

/// 從輸入行移除焦點序列（焦點回報關閉後仍送事件的終端／多工器，避免污染指令）。
pub(crate) fn strip_focus_seqs(line: String) -> String {
    if !line.contains("\x1b[I") && !line.contains("\x1b[O") {
        return line;
    }
    line.replace("\x1b[I", "").replace("\x1b[O", "")
}

/// 回顯用：去掉 ESC 序列與控制字元（保留換行、Tab）。
pub(crate) fn echo_text(bytes: &[u8]) -> String {
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        if b == ESC {
            i += 1;
            if bytes.get(i) == Some(&b'[') {
                i += 1;
                while i < bytes.len() && !(0x40..=0x7e).contains(&bytes[i]) {
                    i += 1;
                }
            }
            i += 1;
            continue;
        }
        if b >= 0x20 || b == b'\n' || b == b'\t' {
            out.push(b);
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// 焦點監看的結果。
pub(crate) enum WatchOutcome {
    /// 未監看、或使用者已開始輸入：交回一般讀行。
    Proceed,
    /// 重新聚焦且符合條件：顯示這一行 recap。
    Recap(String),
    /// 沒有輸入，但要回到迴圈開頭（終端已放得下固定底部區）。
    Wake,
    /// 使用者在空白提示列按 Ctrl+D。
    Eof,
}

/// 提示列等待輸入時的焦點監看（只在具資格的互動 TTY 上進行）。
pub(crate) fn watch_idle_focus(
    recap: &mut AutoRecap,
    session: Option<Uuid>,
    reviews: &BackgroundReviews,
) -> WatchOutcome {
    use std::io::IsTerminal;
    let Some(id) = session else { return WatchOutcome::Proceed };
    if !std::io::stdin().is_terminal()
        || !std::io::stdout().is_terminal()
        || oh_my_moda_ui::stdin_gate::has_pending()
        || oh_my_moda_cli::line_input::stdin_has_buffered_data()
        || !recap.armed(oh_my_moda_config::session_recap::enabled())
    {
        return WatchOutcome::Proceed;
    }
    imp::watch(recap, &id, reviews)
}

pub(super) fn recap_line(id: &Uuid) -> String {
    let summary = recap::generate_summary_for_session(&SessionStore::with_default_dir(), id);
    format!("{AUTO_RECAP_PREFIX}{}", oh_my_moda_agent::terminal_text::for_stdout(&summary))
}

#[cfg(unix)]
pub(super) use imp::set_focus_reporting;

#[cfg(unix)]
pub(super) mod imp {
    use super::line_edit::{Fed, LineEdit};
    use super::*;
    use std::io::{BufRead, Write};

    pub(super) fn watch(recap: &mut AutoRecap, id: &Uuid, reviews: &BackgroundReviews) -> WatchOutcome {
        with_raw_tty(|| {
            set_focus_reporting(true);
            let outcome = watch_loop(recap, id, reviews);
            set_focus_reporting(false);
            outcome
        })
        .unwrap_or(WatchOutcome::Proceed)
    }

    /// 關閉 ICANON／ECHO 執行 `f`，結束後還原；stdin 不是終端時回傳 `None`。
    pub(in crate::interactive) fn with_raw_tty<T>(f: impl FnOnce() -> T) -> Option<T> {
        // 用 dup 的 tty fd 還原 termios：第二次 Ctrl+C 會把 fd 0 換成 /dev/null。
        let tty = unsafe { libc::dup(libc::STDIN_FILENO) };
        if tty < 0 {
            return None;
        }
        let mut orig: libc::termios = unsafe { std::mem::zeroed() };
        if unsafe { libc::tcgetattr(tty, &mut orig) } != 0 {
            unsafe { libc::close(tty) };
            return None;
        }
        let mut raw = orig;
        raw.c_lflag &= !(libc::ICANON | libc::ECHO);
        raw.c_cc[libc::VMIN] = 1;
        raw.c_cc[libc::VTIME] = 0;
        unsafe { libc::tcsetattr(tty, libc::TCSANOW, &raw) };
        let out = f();
        unsafe {
            libc::tcsetattr(tty, libc::TCSANOW, &orig);
            libc::close(tty);
        }
        Some(out)
    }

    pub(in super::super) fn set_focus_reporting(on: bool) {
        let mut out = std::io::stdout();
        let _ = out.write_all(if on { b"\x1b[?1004h" } else { b"\x1b[?1004l" });
        let _ = out.flush();
    }

    fn watch_loop(recap: &mut AutoRecap, id: &Uuid, reviews: &BackgroundReviews) -> WatchOutcome {
        let mut away = false;
        let mut edit = LineEdit::default();
        let mut interrupts = Interrupts::new();
        loop {
            // D-088：背景審查完成且提示列沒有打到一半的字 → 交回互動迴圈注入通知。
            if edit.is_empty() && ready(reviews) {
                return WatchOutcome::Proceed;
            }
            let ready = poll_stdin(100);
            if interrupts.take() {
                edit.clear(); // PromptSigint 已印提示並回到提示列
            }
            if ready <= 0 {
                if back_to_bar(&edit) {
                    return WatchOutcome::Wake;
                }
                continue; // 逾時或 EINTR（Ctrl+C、終端縮放）
            }
            let Some(bytes) = read_available() else {
                return WatchOutcome::Proceed; // EOF／錯誤：交回一般讀行處理
            };
            let (events, rest) = split_focus(&bytes);
            for ev in events {
                match ev {
                    FocusEvent::Lost => away = true,
                    FocusEvent::Gained if away => {
                        away = false;
                        // 已打了一半的字就不插入 recap，以免打亂提示列。
                        if edit.is_empty()
                            && recap.on_focus_return(oh_my_moda_config::session_recap::enabled())
                        {
                            return WatchOutcome::Recap(recap_line(id));
                        }
                    }
                    FocusEvent::Gained => {}
                }
            }
            let mut echo = String::new();
            let fed = edit.feed(&rest, &mut echo);
            write_echo(&echo);
            match fed {
                Fed::Pending => {}
                Fed::Eof => return WatchOutcome::Eof,
                Fed::Line(line) => {
                    oh_my_moda_ui::stdin_gate::push_pending(&line);
                    return WatchOutcome::Proceed;
                }
                Fed::Handover(bytes) => {
                    hand_over(bytes);
                    return WatchOutcome::Proceed;
                }
            }
        }
    }

    /// 終端已放得下固定底部區時，交回打到一半的字並收回逐行提示框；回傳 true 表示要回到迴圈開頭（D-211）。
    pub(in crate::interactive) fn back_to_bar(edit: &LineEdit) -> bool {
        let grown = oh_my_moda_cli::bottom_bar::can_return();
        if grown {
            oh_my_moda_ui::stdin_gate::push_pending(&edit.to_bytes());
            crate::interactive::bar_input::back_to_bar();
        }
        grown
    }

    /// 等待輸入期間的 Ctrl+C。不能以 poll 回傳 EINTR 判斷：終端縮放的訊號也會中斷 poll。
    pub(in crate::interactive) struct Interrupts(u32);

    impl Interrupts {
        pub(in crate::interactive) fn new() -> Self {
            Self(crate::prompt_sigint::presses())
        }

        /// 上次呼叫之後按過 Ctrl+C。
        pub(in crate::interactive) fn take(&mut self) -> bool {
            let now = crate::prompt_sigint::presses();
            std::mem::replace(&mut self.0, now) != now
        }
    }

    pub(in crate::interactive) fn write_echo(echo: &str) {
        if echo.is_empty() {
            return;
        }
        let mut out = std::io::stdout();
        let _ = out.write_all(echo.as_bytes());
        let _ = out.flush();
    }

    /// 貼上：收齊同一波位元組，回顯並存入 pending，交回一般讀行的貼上處理。
    pub(in crate::interactive) fn hand_over(mut rest: Vec<u8>) {
        while poll_stdin(30) > 0 {
            match read_available() {
                Some(more) => rest.extend_from_slice(&split_focus(&more).1),
                None => break,
            }
        }
        write_echo(&echo_text(&rest));
        oh_my_moda_ui::stdin_gate::push_pending(&rest);
    }

    /// poll stdin：>0 可讀（含 HUP）、0 逾時、<0 錯誤（EINTR）。
    pub(in crate::interactive) fn poll_stdin(timeout_ms: i32) -> i32 {
        let mut pfd = libc::pollfd { fd: libc::STDIN_FILENO, events: libc::POLLIN, revents: 0 };
        unsafe { libc::poll(&mut pfd, 1, timeout_ms) }
    }

    /// 讀一次（含 std 內部緩衝）；EOF 或錯誤回傳 None。
    pub(in crate::interactive) fn read_available() -> Option<Vec<u8>> {
        let mut locked = std::io::stdin().lock();
        match locked.fill_buf() {
            Ok(buf) if !buf.is_empty() => {
                let out = buf.to_vec();
                locked.consume(out.len());
                Some(out)
            }
            _ => None,
        }
    }
}

#[cfg(not(unix))]
mod imp {
    use super::*;
    pub(super) fn watch(_recap: &mut AutoRecap, _id: &Uuid, _reviews: &BackgroundReviews) -> WatchOutcome {
        WatchOutcome::Proceed
    }
}

pub(super) mod line_edit;

#[cfg(test)]
mod tests;
