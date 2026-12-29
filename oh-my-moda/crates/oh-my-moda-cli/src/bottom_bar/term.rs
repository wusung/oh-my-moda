//! 終端控制：大小、termios、訊號與緊急還原。
//!
//! 緊急還原（訊號處理函式、`process::exit`、panic）只用原子變數與
//! async-signal-safe 呼叫，不取任何鎖。

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

/// 底部區已設定捲動區域，離開前必須還原。
pub(super) static INSTALLED: AtomicBool = AtomicBool::new(false);
/// 底部區因縮放暫時收起：畫面上沒有，但 ECHO 仍關閉、游標仍隱藏，離開前同樣必須還原。
pub(super) static HIDDEN: AtomicBool = AtomicBool::new(false);
/// 游標停在輸入列，對話區游標存於 DECSC。
pub(super) static AT_INPUT: AtomicBool = AtomicBool::new(false);
/// 互動迴圈已開啟 bracketed paste（DECSET 2004）；緊急還原時一律關閉（REQ-285 AC-285-08）。
static PASTE_ON: AtomicBool = AtomicBool::new(false);

/// 開啟或關閉 bracketed paste 的旗標（與 `ESC[?2004h`／`l` 同步）。
pub fn set_bracketed_paste(on: bool) {
    PASTE_ON.store(on, Ordering::SeqCst);
}

/// 緊急還原時要送出的 bracketed paste 關閉序列（若曾開啟）。
#[cfg(unix)]
fn paste_off_seq() -> &'static str {
    if PASTE_ON.swap(false, Ordering::SeqCst) { "\x1b[?2004l" } else { "" }
}
/// Ctrl+Z 後回到前景：捲動區域與 termios 要重設。
static RESUMED: AtomicBool = AtomicBool::new(false);
/// 收到 SIGWINCH 的次數。
static RESIZES: AtomicU64 = AtomicU64::new(0);

/// 取消捲動區域並清掉底部區；游標停在對話內容之後。清除分成兩段，理由見 `resize::CLEAR_BELOW`：
/// 終端大幅縮窄時，折行會把對話區的游標推到左上角。
const RELEASE: &str = "\x1b7\x1b[r\x1b8\x1b[0m\x1b7\x1b[K\x1b[B\x1b[J\x1b8\x1b[?25h";
const RELEASE_AT_INPUT: &str = "\x1b[r\x1b8\x1b[0m\x1b7\x1b[K\x1b[B\x1b[J\x1b8\x1b[?25h";

pub(super) fn release_seq(at_input: bool) -> &'static str {
    if at_input { RELEASE_AT_INPUT } else { RELEASE }
}

/// 終端縮放的次數；大小變了又變回來時也會增加。
pub(super) fn resizes() -> u64 {
    RESIZES.load(Ordering::SeqCst)
}

/// 剛從 Ctrl+Z 恢復，還沒重設畫面。
pub(super) fn resumed() -> bool {
    RESUMED.load(Ordering::SeqCst)
}

/// 取出並清除「剛從 Ctrl+Z 恢復」旗標。
pub(super) fn take_resumed() -> bool {
    RESUMED.swap(false, Ordering::SeqCst)
}

#[cfg(unix)]
mod imp {
    use super::*;
    use std::sync::OnceLock;

    static ORIGINAL: OnceLock<libc::termios> = OnceLock::new();
    static OLD_TERM: OnceLock<libc::sigaction> = OnceLock::new();
    static OLD_HUP: OnceLock<libc::sigaction> = OnceLock::new();

    /// 終端大小（欄, 列）；核心回報 0（大小未知）或不是 TTY 時為 `None`。
    pub(in super::super) fn size() -> Option<(u16, u16)> {
        // SAFETY: winsize 為純資料結構，ioctl 只寫入該結構。
        let mut ws: libc::winsize = unsafe { std::mem::zeroed() };
        let rc = unsafe { libc::ioctl(libc::STDOUT_FILENO, libc::TIOCGWINSZ, &mut ws) };
        (rc == 0 && ws.ws_col > 0 && ws.ws_row > 0).then_some((ws.ws_col, ws.ws_row))
    }

    fn get(fd: i32) -> Option<libc::termios> {
        // SAFETY: termios 為純資料結構，tcgetattr 只寫入該結構。
        let mut t: libc::termios = unsafe { std::mem::zeroed() };
        (unsafe { libc::tcgetattr(fd, &mut t) } == 0).then_some(t)
    }

    fn update(fd: i32, change: impl Fn(&mut libc::termios)) {
        if let Some(mut t) = get(fd) {
            let before = (t.c_iflag, t.c_lflag);
            change(&mut t);
            if (t.c_iflag, t.c_lflag) != before {
                // SAFETY: 以剛讀出的 termios 修改旗標後寫回。
                unsafe { libc::tcsetattr(fd, libc::TCSANOW, &t) };
            }
        }
    }

    /// turn 期間關閉／恢復 ECHO 與 ICANON。整個 turn 都不用 ICANON，監看週期之間按的
    /// Backspace、Ctrl+U 才不會被核心的行編輯吃掉；提示要整行讀取，所以恢復時開啟。
    pub(in super::super) fn set_echo(on: bool) {
        // 第二次 Ctrl+C 會把 fd 0 換成 /dev/null（prompt_sigint）；此時改用 stdout 的終端還原（SA-303 AC-285-08）。
        // SAFETY: isatty 只查詢 fd。
        let fd = if unsafe { libc::isatty(libc::STDIN_FILENO) } == 1 { libc::STDIN_FILENO } else { libc::STDOUT_FILENO };
        update(fd, |t| {
            if on {
                t.c_lflag |= libc::ECHO | libc::ICANON;
            } else {
                t.c_lflag &= !(libc::ECHO | libc::ICANON);
            }
        });
    }

    /// 閒置讀鍵期間的 cbreak 模式（保留 ISIG）；Drop 還原。
    pub struct KeyMode {
        /// dup 的 tty fd：第二次 Ctrl+C 會把 fd 0 換成 /dev/null。
        fd: i32,
        original: libc::termios,
    }

    impl KeyMode {
        pub fn enter() -> Option<Self> {
            // SAFETY: dup／close 只作用於本行程的 fd。
            let fd = unsafe { libc::dup(libc::STDIN_FILENO) };
            if fd < 0 {
                return None;
            }
            let Some(original) = get(fd) else {
                unsafe { libc::close(fd) };
                return None;
            };
            let mode = Self { fd, original };
            mode.apply();
            Some(mode)
        }

        /// 套用 cbreak（Ctrl+Z 恢復後要重做）。關閉 ICRNL，使 Enter（`\r`）與 Ctrl+J（`\n`）可分辨（REQ-285 FR-285-02；
        /// SA-357 的換行鍵依此）；離開時由 Drop 還原 `original`。
        pub fn apply(&self) {
            update(self.fd, |t| {
                t.c_iflag &= !libc::ICRNL;
                t.c_lflag &= !(libc::ICANON | libc::ECHO);
                t.c_cc[libc::VMIN] = 1;
                t.c_cc[libc::VTIME] = 0;
            });
        }
    }

    impl Drop for KeyMode {
        fn drop(&mut self) {
            // SAFETY: 還原 enter() 保存的 termios 並關閉自己的 fd。
            unsafe {
                libc::tcsetattr(self.fd, libc::TCSANOW, &self.original);
                libc::close(self.fd);
            }
        }
    }

    /// 還原捲動區域與 termios（async-signal-safe）；未安裝時不動作。
    pub fn emergency_restore() {
        // bracketed paste 不依賴底部區是否安裝（極小終端也要關閉，AC-285-14）。
        let paste = paste_off_seq();
        let hidden = HIDDEN.swap(false, Ordering::SeqCst);
        let installed = INSTALLED.swap(false, Ordering::SeqCst);
        // SAFETY: write 為 async-signal-safe。
        unsafe {
            libc::write(libc::STDOUT_FILENO, paste.as_ptr() as *const _, paste.len());
        }
        if !installed && !hidden {
            return;
        }
        let seq = release_seq(AT_INPUT.swap(false, Ordering::SeqCst));
        // SAFETY: write／tcsetattr 為 async-signal-safe。
        unsafe {
            libc::write(libc::STDOUT_FILENO, seq.as_ptr() as *const _, seq.len());
            if let Some(t) = ORIGINAL.get() {
                libc::tcsetattr(libc::STDOUT_FILENO, libc::TCSANOW, t);
            }
        }
    }

    extern "C" fn on_exit() {
        emergency_restore();
    }

    /// SIGTERM／SIGHUP：還原終端後交回原處置。
    extern "C" fn on_terminate(sig: libc::c_int) {
        emergency_restore();
        let old = if sig == libc::SIGTERM { OLD_TERM.get() } else { OLD_HUP.get() };
        if let Some(old) = old {
            // SAFETY: sigaction／raise 為 async-signal-safe；處理函式返回後訊號依原處置送達。
            unsafe {
                libc::sigaction(sig, old, std::ptr::null_mut());
                libc::raise(sig);
            }
        }
    }

    /// Ctrl+Z：先還原終端再停下；回前景後由下一次更新重設。
    extern "C" fn on_suspend(_sig: libc::c_int) {
        emergency_restore();
        // SAFETY: raise 為 async-signal-safe。
        unsafe { libc::raise(libc::SIGSTOP) };
        RESUMED.store(true, Ordering::SeqCst);
    }

    /// SIGWINCH：只計數，由下一次更新重繪。
    extern "C" fn on_resize(_sig: libc::c_int) {
        RESIZES.fetch_add(1, Ordering::SeqCst);
    }

    /// 安裝處理函式並回傳舊處置；原本忽略該訊號時不接管。
    fn trap(sig: libc::c_int, handler: extern "C" fn(libc::c_int)) -> Option<libc::sigaction> {
        // SAFETY: sigaction 以零初始化後填入處理函式。
        unsafe {
            let mut old: libc::sigaction = std::mem::zeroed();
            if libc::sigaction(sig, std::ptr::null(), &mut old) != 0 || old.sa_sigaction == libc::SIG_IGN {
                return None;
            }
            let mut action: libc::sigaction = std::mem::zeroed();
            action.sa_sigaction = handler as *const () as libc::sighandler_t;
            action.sa_flags = libc::SA_RESTART;
            libc::sigemptyset(&mut action.sa_mask);
            (libc::sigaction(sig, &action, std::ptr::null_mut()) == 0).then_some(old)
        }
    }

    /// 記下原 termios，登記離開、panic 與訊號時的還原（每行程一次）。
    pub(in super::super) fn arm() {
        let Some(original) = get(libc::STDIN_FILENO) else { return };
        if ORIGINAL.set(original).is_err() {
            return;
        }
        // SAFETY: 登記無參數的 extern "C" 函式。
        unsafe { libc::atexit(on_exit) };
        // 先存舊處置再可能收到訊號：OnceLock 未設定時 on_terminate 只還原終端。
        if let Some(old) = trap(libc::SIGTERM, on_terminate) {
            let _ = OLD_TERM.set(old);
        }
        if let Some(old) = trap(libc::SIGHUP, on_terminate) {
            let _ = OLD_HUP.set(old);
        }
        trap(libc::SIGTSTP, on_suspend);
        trap(libc::SIGWINCH, on_resize);
        let previous = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            // 其他執行緒的 panic 由 tokio 接住，會話繼續。
            if std::thread::current().name() == Some("main") {
                emergency_restore();
            }
            previous(info);
        }));
    }
}

#[cfg(not(unix))]
mod imp {
    /// 非 Unix 不支援固定底部區，一律用逐行輸出。
    pub(in super::super) fn size() -> Option<(u16, u16)> {
        None
    }
    pub(in super::super) fn set_echo(_on: bool) {}
    pub(in super::super) fn arm() {}
    pub fn emergency_restore() {}
    pub struct KeyMode;
    impl KeyMode {
        pub fn enter() -> Option<Self> {
            None
        }
        pub fn apply(&self) {}
    }
}

pub use imp::{emergency_restore, KeyMode};
pub(super) use imp::{arm, set_echo, size};
