//! 固定底部區的閒置輸入（SA-210）：cbreak 讀鍵，輸入列由 `bottom_bar` 重繪。
//!
//! 每 100ms 檢查一次終端大小、背景審查（D-088）與第一次 Ctrl+C 的提示；
//! 自動 recap 的焦點監看（REQ-092）在具資格時一併進行；剛顯示 `/usage` 時接受 d／w／r（REQ-081）。

use super::auto_recap::{self, AutoRecap, FocusEvent};
use super::usage_view;
use crate::commands::usage::Window;
use oh_my_moda_agent::code_review::background::BackgroundReviews;
use oh_my_moda_cli::bottom_bar::{self, edit::{Editor, Fed}, BUSY};
use oh_my_moda_ui::stdin_gate;
use std::sync::atomic::Ordering;
use uuid::Uuid;

/// 一次閒置等待的結果。
pub(super) enum Read {
    /// 未使用底部區：由一般讀行處理。
    Unused,
    /// 沒有輸入，但要回到迴圈開頭（recap 已顯示，或背景審查完成）。
    Wake,
    Eof,
    /// 一個輸入單元（含結尾 `\n`）。
    Raw(String),
}

/// 顯示提示框前呼叫：此時已到達的輸入（啟動前預打，或上一輪結束前後打的）先存入 pending，
/// 之後逐行、同序提交（FR-154-04）；提示框出現後才一次到達的多行仍視為貼上。
#[cfg(unix)]
pub(super) fn keep_typed_ahead() {
    use std::io::BufRead;
    let mut stdin = std::io::stdin().lock();
    while poll_stdin(0) > 0 {
        let Ok(chunk) = stdin.fill_buf().map(<[u8]>::to_vec) else { return };
        stdin.consume(chunk.len());
        if chunk.is_empty() {
            stdin_gate::push_pending(&[0x04]); // 預打的 Ctrl+D：讀到就沒了，留給輸入列處理
            return;
        }
        stdin_gate::push_pending(&chunk);
    }
}

#[cfg(not(unix))]
pub(super) fn keep_typed_ahead() {}

#[cfg(not(unix))]
pub(super) fn read(_: &mut AutoRecap, _: Option<Uuid>, _: &BackgroundReviews) -> Read {
    Read::Unused
}

#[cfg(unix)]
pub(super) fn read(recap: &mut AutoRecap, session: Option<Uuid>, reviews: &BackgroundReviews) -> Read {
    let enabled = oh_my_moda_config::session_recap::enabled();
    if !bottom_bar::active() {
        if usage_view::watching() {
            return Read::Unused; // 由 `usage_view::watch` 等按鍵
        }
        // 已有打到一半的字時，下面兩種監看都會直接交給阻塞的讀行，不會發現終端放大。
        if stdin_gate::has_pending() || (session.is_none_or(|_| !recap.armed(enabled)) && !reviews.is_running()) {
            return wait_for_space();
        }
        return Read::Unused; // 焦點監看與背景審查各有自己的等待迴圈
    }
    let Some(keys) = bottom_bar::KeyMode::enter() else { return Read::Unused };
    let watch = session.filter(|_| recap.armed(enabled));
    if watch.is_some() {
        auto_recap::set_focus_reporting(true);
    }
    let usage = usage_view::set_shown(None);
    let mut waiter = Waiter { recap, watch, reviews, enabled, away: false, editor: Editor::default(), usage };
    let out = waiter.run(&keys);
    if matches!(out, Read::Wake | Read::Unused) {
        usage_view::set_shown(waiter.usage); // 還沒有輸入：重顯提示列後繼續監看
    }
    if watch.is_some() {
        auto_recap::set_focus_reporting(false);
    }
    drop(keys);
    match out {
        Read::Unused if !usage_view::watching() => wait_for_space(), // 等待輸入中終端縮到放不下
        out => out,
    }
}

/// 逐行輸出中：終端放大到放得下時回到迴圈開頭改用底部區；否則等到有整行可讀。
#[cfg(unix)]
fn wait_for_space() -> Read {
    while !stdin_gate::peek_pending().contains(&b'\n') {
        match bottom_bar::space_available() {
            None => break,
            Some(true) if bottom_bar::can_return() => {
                back_to_bar();
                return Read::Wake;
            }
            Some(_) if poll_stdin(100) > 0 => break,
            Some(_) => {}
        }
    }
    Read::Unused
}

/// 逐行輸出中終端放大，回到迴圈開頭之前呼叫：取出終端行緩衝裡打到一半的字，收回逐行提示框。
#[cfg(unix)]
pub(super) fn back_to_bar() {
    if let Some(_keys) = bottom_bar::KeyMode::enter() {
        keep_typed_ahead();
    }
    bottom_bar::leave_lines();
}

#[cfg(unix)]
struct Waiter<'a> {
    recap: &'a mut AutoRecap,
    /// 監看焦點時的會話 id。
    watch: Option<Uuid>,
    reviews: &'a BackgroundReviews,
    enabled: bool,
    away: bool,
    editor: Editor,
    /// 剛顯示的用量視窗；開始輸入後為 `None`。
    usage: Option<Window>,
}

#[cfg(unix)]
impl Waiter<'_> {
    fn run(&mut self, keys: &bottom_bar::KeyMode) -> Read {
        // 提示框出現前打的字：完整的行依序各自提交，打到一半的留在輸入列。
        let mut typed = stdin_gate::take_pending_bytes();
        // 終端縮到放不下底部區時（turn 期間），輸入列草稿（content.input）可能未進入 stdin_gate pending；
        // 這裡把它取出並清空，讓後續輸入能與它合併（例如「dr」+「aft」=「draft」）。
        // 僅在 turn 期間取用：idle 時 content.input 與編輯器可能不同步（如 ↑ 取回），不得覆蓋。
        let draft = if BUSY.load(Ordering::SeqCst) {
            oh_my_moda_cli::bottom_bar::take_input_draft()
        } else {
            Vec::new()
        };
        if !draft.is_empty() && !typed.starts_with(&draft) {
            typed = [draft, typed].concat();
        }
        if !typed.is_empty() {
            self.usage = None;
        }
        if let Some(done) = self.feed(&typed, false) {
            return done;
        }
        loop {
            if crate::prompt_sigint::take_hint() {
                self.editor.clear();
                bottom_bar::note("Press Ctrl-C again to exit");
            }
            if !bottom_bar::update_input(&self.editor.display(), keys) {
                stdin_gate::push_pending(&self.editor.to_bytes());
                return Read::Unused;
            }
            if self.reviews.has_ready() {
                stdin_gate::push_pending(&self.editor.to_bytes());
                return Read::Wake;
            }
            if poll_stdin(100) <= 0 {
                continue; // 逾時或 EINTR
            }
            let Some(bytes) = read_burst() else { return Read::Eof };
            let (events, bytes) = match self.watch {
                Some(_) => auto_recap::split_focus(&bytes),
                None => (Vec::new(), bytes),
            };
            if self.focus_returned(&events) {
                return Read::Wake;
            }
            // 第一個輸入不是快捷鍵就結束監看（只有焦點事件時 `bytes` 是空的）。
            if let Some(shown) = self.usage.take_if(|_| !bytes.is_empty()) {
                if let Some(line) = usage_view::shortcut(&bytes, shown) {
                    return Read::Raw(line.to_string());
                }
            }
            if let Some(done) = self.feed(&bytes, true) {
                return done;
            }
        }
    }

    /// 處理焦點事件；顯示了 recap 時回傳 true。已打了一半的字就不插入。
    fn focus_returned(&mut self, events: &[FocusEvent]) -> bool {
        let Some(id) = self.watch else { return false };
        for event in events {
            let was_away = std::mem::replace(&mut self.away, *event == FocusEvent::Lost);
            if was_away && !self.away && self.editor.is_empty() && self.recap.on_focus_return(self.enabled) {
                bottom_bar::note(&auto_recap::recap_line(&id));
                return true;
            }
        }
        false
    }

    /// `burst`：同一次讀到多行（沒有 bracketed paste 的貼上）時整批視為一個單元（AC-201-05）。
    fn feed(&mut self, bytes: &[u8], burst: bool) -> Option<Read> {
        match self.editor.feed(bytes) {
            Fed::Pending | Fed::Up(_) => None, // 閒置時佇列是空的，這個 editor 不回報 ↑
            Fed::Eof => Some(Read::Eof),
            Fed::Line(line) if burst && line.rest.contains(&b'\n') && !line.rest.contains(&0x1b) => {
                Some(Read::Raw(line.text + &String::from_utf8_lossy(&line.rest)))
            }
            Fed::Line(line) => {
                stdin_gate::push_pending(&line.rest);
                Some(Read::Raw(line.text))
            }
        }
    }
}

/// poll stdin：>0 可讀（含 HUP）、0 逾時、<0 錯誤（EINTR）。
#[cfg(unix)]
fn poll_stdin(timeout_ms: i32) -> i32 {
    let mut pfd = libc::pollfd { fd: libc::STDIN_FILENO, events: libc::POLLIN, revents: 0 };
    // SAFETY: pfd 為有效的單一 pollfd。
    unsafe { libc::poll(&mut pfd, 1, timeout_ms) }
}

/// 讀完目前可讀的位元組；EOF 或錯誤回傳 `None`。結尾是 ESC 時短暫等待序列其餘部分。
#[cfg(unix)]
fn read_burst() -> Option<Vec<u8>> {
    use std::io::BufRead;
    let mut out: Vec<u8> = Vec::new();
    loop {
        let mut locked = std::io::stdin().lock();
        match locked.fill_buf() {
            Ok(buf) if !buf.is_empty() => {
                let n = buf.len();
                out.extend_from_slice(buf);
                locked.consume(n);
            }
            _ if out.is_empty() => return None,
            _ => return Some(out),
        }
        let wait = if out.last() == Some(&0x1b) { 30 } else { 0 };
        if poll_stdin(wait) <= 0 {
            return Some(out);
        }
    }
}
