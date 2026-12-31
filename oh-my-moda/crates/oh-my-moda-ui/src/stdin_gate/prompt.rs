//! 詢問的唯一入口（D-149）：只有詢問顯示之後輸入的內容才能當答案。
//!
//! 固定順序：宣告等待 → 取得 stdin 鎖 → 既有輸入移到保留區 → 印出詢問 → 讀答案。
//! 既有輸入有三個來源：監看器已讀走的 pending、標準輸入的內部緩衝、終端尚未讀取的內容
//!（含整行模式下還沒按 Enter 的字）。stdin 不是終端時不移走，照舊先取 pending 再讀。

use super::answer::strip_sequences;
use super::cancel;
use super::*;
use std::io::StdinLock;

/// 顯示詢問前最多移走的位元組數；超過表示輸入一直湧入，無法分辨先後，放棄詢問。
#[cfg(unix)]
const MAX_EARLY: usize = 1 << 20;

/// 詢問的讀法。
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    /// 逐鍵（`select_menu`），由呼叫端切換終端模式。
    Keys,
    /// 一行答案；回合進行中時，單獨的 Esc 會中斷回合（D-218）。
    Line,
    /// 固定底部區的選單（`menu`）；終端已在逐字、不回顯的模式。
    Menu,
}

/// 進行中的詢問：持有 stdin，存在期間監看器不讀。結束時沒用到的位元組放回 pending。
pub(crate) struct Prompt {
    // 欄位依序釋放：先還原終端設定，再放開 stdin，最後宣告提示結束。
    #[cfg(unix)]
    esc_key: Option<esc_key::EscKey>,
    stdin: StdinLock<'static>,
    _guard: PromptGuard,
    cancels: usize,
    tty: bool,
    /// 已讀出、尚未取用。
    unread: Vec<u8>,
    /// 本執行緒中目前生效的單一詢問取消權杖（`None` 時不受 `CancelToken` 控制）。
    token: Option<cancel::CancelToken>,
}

impl Prompt {
    /// 移走既有輸入；返回後才可以印出詢問。被中斷（含先按的 Esc）時為錯誤。
    pub(crate) fn open() -> io::Result<Self> {
        Self::start(Kind::Keys)
    }

    pub(super) fn start(kind: Kind) -> io::Result<Self> {
        let cancels = CANCELS.load(Ordering::SeqCst);
        let token = cancel::current();
        let guard = PromptGuard::new(if kind == Kind::Menu { PromptPhase::Menu } else { PromptPhase::Line });
        let mut stdin = io::stdin().lock();
        #[cfg(unix)]
        let esc_key = if kind == Kind::Line && ESC_LISTENING.load(Ordering::SeqCst) { esc_key::EscKey::listen() } else { None };
        let tty = set_aside(&mut stdin)?;
        let unread = if tty { Vec::new() } else { take_pending_bytes() };
        let prompt = Self {
            #[cfg(unix)]
            esc_key,
            stdin,
            _guard: guard,
            cancels,
            tty,
            unread,
            token,
        };
        prompt.check_cancelled()?;
        Ok(prompt)
    }

    /// 讀到換行（含）或 EOF。
    fn read_line(&mut self) -> io::Result<Vec<u8>> {
        loop {
            if let Some(end) = self.unread.iter().position(|&b| b == b'\n') {
                return Ok(self.unread.drain(..=end).collect());
            }
            if !self.fill()? {
                return Ok(std::mem::take(&mut self.unread));
            }
        }
    }

    /// 讀一個位元組；EOF 為 `None`。
    pub(crate) fn read_byte(&mut self) -> io::Result<Option<u8>> {
        if self.unread.is_empty() && !self.fill()? {
            return Ok(None);
        }
        Ok(Some(self.unread.remove(0)))
    }

    /// 讀一個位元組，最多等 `wait`（`None` 為不限）。逾時回 [`Timed::Timeout`]，EOF 回 [`Timed::Eof`]。
    /// 供單獨 Esc 判定：ESC 後等不到後續位元組即視為單獨的 Esc（SA-191 裁決 A）。
    /// 非 Unix 沒有 `poll`，無法逾時，會一直等到下一個位元組。
    pub(crate) fn read_timed(&mut self, wait: Option<std::time::Duration>) -> io::Result<crate::select_menu::Timed> {
        use crate::select_menu::Timed;
        if self.unread.is_empty() {
            #[cfg(unix)]
            {
                let deadline = wait.map(|w| std::time::Instant::now() + w);
                loop {
                    self.check_cancelled()?;
                    if poll_stdin(20) != 0 {
                        break;
                    }
                    if deadline.is_some_and(|at| std::time::Instant::now() >= at) {
                        return Ok(Timed::Timeout);
                    }
                    if let Some(idle) = PROMPT_IDLE.get() {
                        idle();
                    }
                }
            }
            #[cfg(not(unix))]
            let _ = wait;
            if !self.fill()? {
                return Ok(Timed::Eof);
            }
        }
        Ok(Timed::Byte(self.unread.remove(0)))
    }

    /// 等待並讀入更多位元組；EOF 回傳 `false`。
    fn fill(&mut self) -> io::Result<bool> {
        loop {
            if let Err(e) = self.check_cancelled() {
                self.unread.clear(); // 打到一半的答案不留給下一則訊息
                return Err(e);
            }
            // 每 20ms 檢查一次是否已取消。終端的內部緩衝在 open 時已清空，poll 看得到全部輸入。
            #[cfg(unix)]
            if (self.tty || prompt_hook_installed()) && poll_stdin(20) == 0 {
                if let Some(idle) = PROMPT_IDLE.get() {
                    idle();
                }
                continue;
            }
            let chunk = match self.stdin.fill_buf() {
                Ok(chunk) => chunk,
                Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                Err(e) => return Err(e),
            };
            // 非終端只取到換行，其餘留在標準輸入的緩衝給後續讀取者。
            let line_end = chunk.iter().position(|&b| b == b'\n').map(|i| i + 1);
            let n = if self.tty { chunk.len() } else { line_end.unwrap_or(chunk.len()) };
            self.unread.extend_from_slice(&chunk[..n]);
            self.stdin.consume(n);
            #[cfg(unix)]
            if self.escape_pressed()? {
                self.unread.clear(); // 打到一半的答案丟棄
                report_esc();
                esc_key::erase_echo();
                return Err(cancelled());
            }
            return Ok(n > 0);
        }
    }

    /// 剛讀到的內容以 ESC 結尾時，再等後續位元組，分辨單獨的 Esc 與方向鍵等序列。
    /// 整行模式下看不到還沒按 Enter 的後續位元組，因此暫時切到逐字模式讀完。
    #[cfg(unix)]
    fn escape_pressed(&mut self) -> io::Result<bool> {
        if self.esc_key.is_none() || self.unread.last() != Some(&ESC) {
            return Ok(false);
        }
        let Some(current) = esc_key::termios() else { return Ok(false) };
        drain_terminal(&mut self.stdin, &current, false, &mut self.unread)?;
        Ok(split_esc(&self.unread).0)
    }

    /// 目前已送達的位元組，不等待。
    pub(super) fn take_ready(&mut self) -> io::Result<Vec<u8>> {
        let mut bytes = Vec::new();
        #[cfg(unix)]
        if let Some(current) = esc_key::termios() {
            drain_terminal(&mut self.stdin, &current, false, &mut bytes)?;
        }
        Ok(bytes)
    }

    /// 等到有輸入，回傳一次送達的全部位元組；結尾的 ESC 與貼上標記等後續到齊。EOF 為空的。
    /// 等待期間每 20 ms 呼叫 `idle`；它回傳 `false` 時不再等待，結果為 `None`。
    pub(super) fn read_ready(&mut self, idle: fn() -> bool) -> io::Result<Option<Vec<u8>>> {
        #[cfg(unix)]
        while poll_stdin(20) == 0 {
            self.check_cancelled()?;
            if !idle() {
                return Ok(None);
            }
        }
        #[cfg(not(unix))]
        let _ = idle;
        self.check_cancelled()?;
        self.take_ready().map(Some)
    }

    fn check_cancelled(&self) -> io::Result<()> {
        let globally = CANCELS.load(Ordering::SeqCst) != self.cancels;
        let by_token = self.token.as_ref().is_some_and(|token| token.is_cancelled());
        if globally || by_token { Err(cancelled()) } else { Ok(()) }
    }
}

impl Drop for Prompt {
    fn drop(&mut self) {
        push_pending(&self.unread);
    }
}

pub(super) fn cancelled() -> io::Error {
    io::Error::other("prompt cancelled")
}

/// 以 `show` 印出詢問，再讀一行答案附加到 `buf`；回傳位元組數，0 為 EOF。
/// `show` 執行前輸入的內容不會成為答案；重新詢問時須再呼叫一次。
/// 被 [`cancel_prompts`] 或 Esc 中斷時為錯誤，呼叫端一律視為拒絕。回合中的呼叫端還要在 [`esc_seen`]
/// 期間等待回合被中斷，不得先回報結果：監看端每 50 ms 才檢查一次，期間會跳出下一個詢問（D-218）。
pub fn ask_line(show: impl FnOnce() -> io::Result<()>, buf: &mut String) -> io::Result<usize> {
    let mut prompt = Prompt::start(Kind::Line)?;
    show()?;
    let line = prompt.read_line()?;
    let visible = strip_sequences(&line);
    let text = String::from_utf8_lossy(&visible);
    buf.push_str(&text);
    Ok(line.len())
}

/// 把既有輸入移到保留區；回傳 stdin 是否為終端（不是終端時什麼都不做）。
#[cfg(unix)]
fn set_aside(stdin: &mut StdinLock<'_>) -> io::Result<bool> {
    // SAFETY: termios 為純資料結構，tcgetattr 只寫入該結構。
    let mut original: libc::termios = unsafe { std::mem::zeroed() };
    if unsafe { libc::tcgetattr(libc::STDIN_FILENO, &mut original) } != 0 {
        return Ok(false);
    }
    hold(&[]);
    let mid_paste = paste_open(&peek_pending(), false);
    let mut early = Vec::new();
    let drained = drain_terminal(stdin, &original, mid_paste, &mut early);
    if original.c_lflag & libc::ICANON != 0 {
        early.retain(|&b| b != 0); // 整行模式下的 Ctrl+D 切換後讀到 NUL
    }
    let (esc, rest) = split_esc(&early);
    hold(&rest);
    drained?;
    // 先按的 Esc：回合進行中就中斷，不顯示詢問；否則沒有可中斷的對象，丟棄。
    if esc && report_esc() { Err(cancelled()) } else { Ok(true) }
}

#[cfg(not(unix))]
fn set_aside(_stdin: &mut StdinLock<'_>) -> io::Result<bool> {
    use std::io::IsTerminal;
    let tty = io::stdin().is_terminal();
    if tty {
        hold(&[]);
    }
    Ok(tty)
}

/// 讀出標準輸入緩衝與終端內的所有位元組。暫時改用不等待的逐字模式，讀完還原。
#[cfg(unix)]
fn drain_terminal(stdin: &mut StdinLock<'_>, original: &libc::termios, mid_paste: bool, out: &mut Vec<u8>) -> io::Result<()> {
    let mut raw = *original;
    raw.c_lflag &= !libc::ICANON;
    raw.c_cc[libc::VMIN] = 0;
    raw.c_cc[libc::VTIME] = 0;
    loop {
        set_termios(&raw)?;
        let read = read_ready(stdin, mid_paste, out);
        set_termios(original)?;
        read?;
        // 還原前一刻才到的字會變成可讀的半行：再移走一次，不留給答案。
        if poll_stdin(0) != libc::POLLIN {
            return Ok(());
        }
    }
}

#[cfg(unix)]
fn read_ready(stdin: &mut StdinLock<'_>, mid_paste: bool, out: &mut Vec<u8>) -> io::Result<()> {
    loop {
        match stdin.fill_buf() {
            Ok(chunk) if !chunk.is_empty() => {
                let n = chunk.len();
                out.extend_from_slice(chunk);
                stdin.consume(n);
                if out.len() > MAX_EARLY {
                    return Err(io::Error::other("too much input before the prompt"));
                }
            }
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
            // 沒有更多了；序列或貼上只到一半時稍候其餘部分，避免後半段變成答案。
            _ => {
                let wait = match out.last() {
                    _ if paste_open(out, mid_paste) => 100,
                    Some(&ESC) => 30,
                    _ => return Ok(()),
                };
                if poll_stdin(wait) != libc::POLLIN {
                    return Ok(());
                }
            }
        }
    }
}

/// `bytes` 結束時是否還在 bracketed paste 內；`before` 為之前的狀態。
#[cfg(unix)]
fn paste_open(bytes: &[u8], before: bool) -> bool {
    let last = |mark: &[u8]| bytes.windows(mark.len()).rposition(|w| w == mark);
    match (last(b"\x1b[200~"), last(b"\x1b[201~")) {
        (None, None) => before,
        (start, end) => start > end,
    }
}

#[cfg(unix)]
pub(super) fn set_termios(termios: &libc::termios) -> io::Result<()> {
    // SAFETY: 傳入有效的 termios。
    if unsafe { libc::tcsetattr(libc::STDIN_FILENO, libc::TCSANOW, termios) } == 0 {
        Ok(())
    } else {
        Err(io::Error::last_os_error())
    }
}

/// 等待 stdin 可讀，回傳 poll 的 `revents`；逾時、EINTR 為 0，對端已關閉時含 `POLLHUP`。
#[cfg(unix)]
fn poll_stdin(timeout_ms: i32) -> libc::c_short {
    let mut pfd = libc::pollfd { fd: libc::STDIN_FILENO, events: libc::POLLIN, revents: 0 };
    // SAFETY: pfd 為有效的單一 pollfd。
    if unsafe { libc::poll(&mut pfd, 1, timeout_ms) } > 0 { pfd.revents } else { 0 }
}
