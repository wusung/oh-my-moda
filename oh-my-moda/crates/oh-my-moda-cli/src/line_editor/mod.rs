//! REQ-285：互動輸入的 raw-mode 行編輯器（取代 D-018 cooked mode）。
//!
//! stdin 為 TTY 的互動 session 在第一個提示時進入 raw，之後整個 session 保持 raw
//! （Lead 裁決 2），由讀鍵執行緒緩衝 type-ahead；非 TTY 一律走 [`crate::line_input`]
//! 整行讀取，不進 raw（AC-285-10）。Windows 尚未支援 raw 路徑，同樣走整行讀取。
//!
//! 分檔：`decode` 按鍵解碼、`buffer` 緩衝編輯、`draw` 重繪、`term` 終端模式與還原、
//! `reader` type-ahead 讀鍵執行緒、`edit` 行編輯迴圈。

pub mod buffer;
pub mod decode;
pub mod draw;
#[cfg(unix)]
pub mod edit;
#[cfg(unix)]
mod reader;
#[cfg(unix)]
mod term;

use crate::line_input::NextLine;

/// stdin 為 TTY 且平台支援 raw 路徑。
pub fn enabled(is_interactive: bool) -> bool {
    cfg!(unix) && is_interactive
}

/// REPL 讀下一個輸入單元。TTY 走行編輯器（`pre_typed`＝啟動時 stdin 已有預先輸入：
/// 各行各自提交，不併貼上爆發）；否則走現行整行讀取。
pub fn next_line(is_interactive: bool, pre_typed: bool) -> NextLine {
    #[cfg(unix)]
    if enabled(is_interactive) && start() {
        return match edit::edit(edit::Mode::Prompt { merge_burst: !pre_typed }) {
            edit::Outcome::Line(line) => NextLine::Line(line),
            edit::Outcome::Exit => NextLine::Eof,
        };
    }
    let _ = pre_typed;
    crate::line_input::next_stdin_line(is_interactive)
}

/// 進入 raw 並啟動讀鍵執行緒；已啟動直接回 true，進入失敗回 false（退回整行讀取）。
#[cfg(unix)]
fn start() -> bool {
    if reader::started() {
        return term::is_raw() || term::enter_raw();
    }
    // 進入 raw 前已在核心緩衝的完整行已被核心回顯過（預先輸入），不再回顯。
    let mut pending: libc::c_int = 0;
    // SAFETY: FIONREAD 寫入一個 int。
    unsafe { libc::ioctl(libc::STDIN_FILENO, libc::FIONREAD, &mut pending) };
    if !term::enter_raw() {
        return false;
    }
    let mut pre = vec![0u8; pending.max(0) as usize];
    let mut got = 0usize;
    while got < pre.len() {
        // SAFETY: 讀入 pre 尚未填的部分；資料已在緩衝，不會阻塞。
        let n = unsafe { libc::read(libc::STDIN_FILENO, pre[got..].as_mut_ptr() as *mut _, pre.len() - got) };
        if n <= 0 {
            break;
        }
        got += n as usize;
    }
    pre.truncate(got);
    reader::start(&pre);
    oh_my_moda_ui::stdin_gate::set_reader(reply_line);
    true
}

/// 回合中的確認提示讀一行（[`oh_my_moda_ui::stdin_gate`] 的註冊函式）。
/// 行編輯器未啟用回 `None`（呼叫端改用 stdin）；Ctrl-C／EOF 回 `Ok(0)`。
#[cfg(unix)]
fn reply_line(buf: &mut String) -> Option<std::io::Result<usize>> {
    if !term::is_raw() {
        return None;
    }
    match edit::edit(edit::Mode::Reply) {
        edit::Outcome::Line(line) => {
            buf.push_str(&line);
            Some(Ok(line.len()))
        }
        edit::Outcome::Exit => Some(Ok(0)),
    }
}

#[cfg(unix)]
pub use reader::TurnKey;

/// 中斷進行中回合的按鍵（非 unix 無 raw 路徑，不會產生）。
#[cfg(not(unix))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TurnKey {
    CtrlC,
    Esc,
}

/// 一個回合期間的按鍵中斷登記（FR-285-06；由 `turn_interrupt::run` 持有並輪詢）。
/// drop 時撤銷登記。
pub struct TurnKeys(());

/// 回合開始時登記：行編輯器的讀鍵執行緒已啟動才回 `Some`（此時 stdin 由它獨佔，
/// 呼叫端不可另起 stdin 監看）。
pub fn arm_turn_keys() -> Option<TurnKeys> {
    #[cfg(unix)]
    if reader::arm_interrupt() {
        return Some(TurnKeys(()));
    }
    None
}

impl TurnKeys {
    /// 取出回合中按下的中斷鍵（Ctrl-C 或單獨 Esc）。
    pub fn take(&self) -> Option<TurnKey> {
        #[cfg(unix)]
        return reader::take_interrupt();
        #[cfg(not(unix))]
        None
    }
}

impl Drop for TurnKeys {
    fn drop(&mut self) {
        #[cfg(unix)]
        reader::disarm_interrupt();
    }
}

/// 互動 session 的終端還原 guard：drop 時還原 termios 並關閉 bracketed paste
/// （FR-285-08；atexit／panic hook／signal handler 另由 `term` 安裝）。
pub struct SessionGuard(());

impl SessionGuard {
    pub fn new() -> Self {
        SessionGuard(())
    }
}

impl Default for SessionGuard {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for SessionGuard {
    fn drop(&mut self) {
        #[cfg(unix)]
        term::restore();
    }
}

/// 執行外部互動程式（`$EDITOR`、shell）期間交出終端：暫停讀鍵並切回 cooked；
/// 回傳的 guard drop 時重新進入 raw（FR-285-08）。
pub struct Suspend {
    #[cfg(unix)]
    was_raw: bool,
}

pub fn suspend() -> Suspend {
    #[cfg(unix)]
    {
        let was_raw = term::is_raw();
        if was_raw {
            reader::set_paused(true);
            term::restore();
        }
        Suspend { was_raw }
    }
    #[cfg(not(unix))]
    Suspend {}
}

impl Drop for Suspend {
    fn drop(&mut self) {
        #[cfg(unix)]
        if self.was_raw {
            term::enter_raw();
            reader::set_paused(false);
        }
    }
}
