//! Unix：關閉 `ECHO`、保留整行模式。以 `poll` 短間隔等待，每輪檢查 Ctrl+C 與期限；
//! 不另開讀取執行緒，任何結束路徑都不會留下仍在讀 stdin 的執行緒（SA-064）。

use super::signals::{self, Signals};
use super::{decode, show, Answer, Ask, PASTE_END, PASTE_START};
use crate::stdin_gate;
use std::io::{self, BufRead, StdinLock, Write};
use std::os::fd::RawFd;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

/// 訊號可能送到其他執行緒而不會中斷 `poll`，所以每隔這段時間主動檢查旗標。
const POLL_INTERVAL: Duration = Duration::from_millis(100);
/// 丟棄輸入時，安靜這麼久才算貼上的內容已全部到達。
const QUIET: Duration = Duration::from_millis(60);
/// 丟棄輸入的時間上限。
const DISCARD_LIMIT: Duration = Duration::from_secs(1);

/// 套用終端設定的函式；測試以此注入失敗。
pub(super) type Apply = fn(RawFd, &libc::termios) -> io::Result<()>;

/// 存在期間終端不回顯；見模組說明。
pub struct SecretPrompt {
    fd: RawFd,
    shown: libc::termios,
    hidden: libc::termios,
    signals: Option<Signals>,
    /// 讀 stdin 時持有，其他執行緒不會同時讀。
    stdin: Option<StdinLock<'static>>,
    deadline: Instant,
    /// 已讀出、尚未取用。
    unread: Vec<u8>,
    /// 讀到貼上的開頭標記，還沒讀到結尾標記。
    pasting: bool,
    closed: bool,
}

impl SecretPrompt {
    /// 關閉 stdin 終端的回顯。無法確認已關閉時為錯誤，此時不得提示或讀取。
    pub fn open(timeout: Duration) -> io::Result<Self> {
        let stdin = io::stdin().lock();
        let mut prompt = Self::start(libc::STDIN_FILENO, timeout, apply)?;
        prompt.stdin = Some(stdin);
        prompt.take_buffered();
        Ok(prompt)
    }

    /// 同 [`Self::open`]，但使用指定的終端（測試用）。
    #[doc(hidden)]
    pub fn open_on(fd: RawFd, timeout: Duration) -> io::Result<Self> {
        Self::start(fd, timeout, apply)
    }

    pub(super) fn start(fd: RawFd, timeout: Duration, apply: Apply) -> io::Result<Self> {
        let shown = current(fd)?;
        let mut hidden = shown;
        hidden.c_lflag &= !(libc::ECHO | libc::ECHONL);
        // 先接管訊號再關閉回顯：中間被終止也會還原。之後的錯誤由 Drop 還原。
        let prompt = Self {
            fd,
            shown,
            hidden,
            signals: Some(Signals::install(fd, shown, hidden)),
            stdin: None,
            deadline: Instant::now() + timeout,
            unread: Vec::new(),
            pasting: false,
            closed: false,
        };
        // `tcsetattr` 只要有一項設定成功就回報成功，所以要讀回來確認。
        let off = apply(fd, &hidden).and_then(|()| current(fd)).map(|now| now.c_lflag & libc::ECHO == 0);
        match off {
            Ok(true) => Ok(prompt),
            other => {
                prompt.abandon();
                Err(other.err().unwrap_or_else(|| io::Error::other("the terminal kept echo on")))
            }
        }
    }

    /// 沒有開始讀取：只還原設定，不丟棄輸入。
    fn abandon(mut self) {
        self.restore(libc::TCSANOW);
    }

    /// 標準輸入的內部緩衝可能還有先前多讀的內容，`poll` 看不到；取出後就只讀 fd。
    fn take_buffered(&mut self) {
        self.set_raw(0);
        if let Some(stdin) = self.stdin.as_mut() {
            if let Ok(chunk) = stdin.fill_buf() {
                let n = chunk.len();
                self.unread.extend(chunk.iter().filter(|&&b| b != 0)); // 整行模式的 Ctrl+D 切換後讀到 NUL
                stdin.consume(n);
            }
        }
        let _ = apply(self.fd, &self.hidden);
    }

    /// 暫時改用逐字模式（仍不回顯）：看得到還沒按 Enter 的內容。`min` 為 0 時讀取不等待。
    fn set_raw(&self, min: libc::cc_t) {
        let mut raw = self.hidden;
        raw.c_lflag &= !libc::ICANON;
        raw.c_cc[libc::VMIN] = min;
        raw.c_cc[libc::VTIME] = 0;
        let _ = apply(self.fd, &raw);
    }

    const NEVER_STOP: AtomicBool = AtomicBool::new(false);

    /// 每 `POLL_INTERVAL` 檢查一次 `stop`；變成 true 時回 `None`，不再讀取輸入。
    fn read_line_inner(&mut self, stop: &AtomicBool) -> Option<Answer> {
        loop {
            if stop.load(Ordering::Relaxed) {
                return None;
            }
            // 先看 Ctrl+C：取消優先於已讀到的整行。
            if signals::interrupted() {
                return Some(Answer::Interrupted);
            }
            if let Some(end) = self.unread.iter().position(|&b| b == b'\n') {
                let line = self.unread.drain(..=end).collect();
                return Some(self.finish_line(line));
            }
            let remaining = self.deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return Some(Answer::TimedOut);
            }
            match poll(self.fd, remaining.min(POLL_INTERVAL)) {
                Ok(0) => continue,
                Ok(_) => {}
                Err(_) => return Some(Answer::Closed),
            }
            match self.fill() {
                Ok(true) => {}
                Ok(false) if self.unread.is_empty() => return Some(Answer::Closed),
                Ok(false) => {
                    let line = std::mem::take(&mut self.unread);
                    return Some(self.finish_line(line));
                }
                Err(_) => return Some(Answer::Closed),
            }
        }
    }

    fn read_line(&mut self) -> Answer {
        self.read_line_inner(&Self::NEVER_STOP).expect("NEVER_STOP 永不為 true")
    }

    /// 同 `ask`，但 `stop` 變成 true 時回 `None`。
    pub fn ask_until(&mut self, out: &mut dyn Write, prompt: &str, stop: &AtomicBool) -> Option<Answer> {
        show(out, prompt);
        self.read_line_inner(stop)
    }

    fn finish_line(&mut self, line: Vec<u8>) -> Answer {
        let last = |mark: &str| line.windows(mark.len()).rposition(|w| w == mark.as_bytes());
        self.pasting = match (last(PASTE_START), last(PASTE_END)) {
            (None, None) => self.pasting,
            (start, end) => start > end,
        };
        let answer = decode(line);
        if signals::interrupted() { Answer::Interrupted } else { answer }
    }

    /// 讀一次；輸入已結束時為 `false`。
    fn fill(&mut self) -> io::Result<bool> {
        let mut buf = [0u8; 4096];
        // SAFETY: buf 在呼叫期間有效，長度即其大小。
        let n = unsafe { libc::read(self.fd, buf.as_mut_ptr().cast(), buf.len()) };
        match usize::try_from(n) {
            Ok(n) => {
                self.unread.extend_from_slice(&buf[..n]);
                Ok(n > 0)
            }
            Err(_) => {
                let err = io::Error::last_os_error();
                if is_transient(&err) { Ok(true) } else { Err(err) }
            }
        }
    }

    /// 金鑰之後才到的貼上結尾標記不屬於下一則訊息：讀到為止並移除。
    fn take_paste_end(&mut self) {
        let end = PASTE_END.as_bytes();
        self.set_raw(1);
        loop {
            if let Some(at) = self.unread.windows(end.len()).position(|w| w == end) {
                self.unread.drain(..at + end.len()).for_each(drop);
                return;
            }
            if !matches!(poll(self.fd, POLL_INTERVAL), Ok(libc::POLLIN)) || !matches!(self.fill(), Ok(true)) {
                return;
            }
        }
    }

    /// 丟棄還沒讀的輸入：自己的、`stdin_gate` 的與終端的，直到沒有新的內容到達。
    fn discard(&mut self) {
        self.unread.clear();
        if self.stdin.is_some() {
            stdin_gate::take_pending_bytes();
        }
        self.set_raw(1);
        let limit = Instant::now() + DISCARD_LIMIT;
        loop {
            // SAFETY: 只作用於呼叫端持有的 fd。
            unsafe { libc::tcflush(self.fd, libc::TCIFLUSH) };
            if Instant::now() >= limit || !matches!(poll(self.fd, QUIET), Ok(libc::POLLIN)) {
                return;
            }
        }
    }

    /// 先還原回顯，再還原訊號處置，避免中間被訊號終止而停在不回顯。
    fn restore(&mut self, action: libc::c_int) {
        self.closed = true;
        let Some(mut signals) = self.signals.take() else { return };
        signals.release_suspend();
        // SAFETY: shown 由開啟時的 tcgetattr 填入。
        unsafe { libc::tcsetattr(self.fd, action, &self.shown) };
        drop(signals);
    }
}

impl Ask for SecretPrompt {
    fn ask(&mut self, out: &mut dyn Write, prompt: &str) -> Answer {
        show(out, prompt);
        self.read_line()
    }

    fn end_line(&mut self, out: &mut dyn Write, shown: &str) {
        show(out, &format!("{shown}\n"));
    }

    fn accept(&mut self) {
        if self.closed {
            return;
        }
        if self.pasting {
            self.take_paste_end();
        }
        self.restore(libc::TCSANOW);
        if self.stdin.is_some() {
            stdin_gate::push_pending(&std::mem::take(&mut self.unread));
        }
    }
}

impl Drop for SecretPrompt {
    fn drop(&mut self) {
        if !self.closed {
            self.discard();
            self.restore(libc::TCSAFLUSH); // 還原的同時再丟棄一次
        }
    }
}

fn current(fd: RawFd) -> io::Result<libc::termios> {
    // SAFETY: termios 以零初始化後由 tcgetattr 填入，失敗即不使用。
    unsafe {
        let mut t: libc::termios = std::mem::zeroed();
        if libc::tcgetattr(fd, &mut t) == 0 { Ok(t) } else { Err(io::Error::last_os_error()) }
    }
}

fn apply(fd: RawFd, t: &libc::termios) -> io::Result<()> {
    // SAFETY: 傳入有效的 termios。
    if unsafe { libc::tcsetattr(fd, libc::TCSANOW, t) } == 0 { Ok(()) } else { Err(io::Error::last_os_error()) }
}

/// 等待 fd 可讀，回傳 `revents`（含 EOF／掛斷，由後續 read 判定）；逾時或被訊號中斷為 0。
fn poll(fd: RawFd, wait: Duration) -> io::Result<libc::c_short> {
    let mut pfd = libc::pollfd { fd, events: libc::POLLIN, revents: 0 };
    // 不足 1 ms 進位為 1，避免逾時前空轉。
    let ms = wait.as_millis().max(1) as libc::c_int;
    // SAFETY: pfd 在呼叫期間有效，數量為 1。
    match unsafe { libc::poll(&mut pfd, 1, ms) } {
        n if n > 0 => Ok(pfd.revents),
        0 => Ok(0),
        _ => {
            let err = io::Error::last_os_error();
            if is_transient(&err) { Ok(0) } else { Err(err) }
        }
    }
}

fn is_transient(err: &io::Error) -> bool {
    matches!(err.kind(), io::ErrorKind::Interrupted | io::ErrorKind::WouldBlock)
}
