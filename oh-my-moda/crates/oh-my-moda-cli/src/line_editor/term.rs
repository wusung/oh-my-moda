//! REQ-285 終端模式：進入／還原 raw，並保證每種結束方式都還原（FR-285-08）。
//!
//! raw 以 termios 直接設定（關 ICANON、ECHO、ISIG、IEXTEN、IXON、ICRNL），
//! **保留 OPOST**：會話其餘輸出仍以 `println!` 換行，不需逐處改成 `\r\n`
//! （crossterm 的 `enable_raw_mode` 走 cfmakeraw 會關 OPOST）。
//!
//! 還原路徑：[`super::SessionGuard`] drop（正常結束、`/exit`、兩次 Ctrl-C／Ctrl-D、
//! stdin EOF）、`atexit`（`std::process::exit`）、panic hook、SIGTERM／SIGHUP／SIGINT
//! handler。還原只用 `tcsetattr`＋`write`，可在 signal handler 內呼叫。

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Once, OnceLock};

/// 進入時啟用、離開時關閉 bracketed paste（DECSET 2004，FR-285-05）。
pub const PASTE_ON: &[u8] = b"\x1b[?2004h";
pub const PASTE_OFF: &[u8] = b"\x1b[?2004l";

static ORIG: OnceLock<libc::termios> = OnceLock::new();
static RAW: AtomicBool = AtomicBool::new(false);
static HOOKS: Once = Once::new();

const SIGNALS: [libc::c_int; 3] = [libc::SIGTERM, libc::SIGHUP, libc::SIGINT];
/// 安裝前的 handler（依 SIGNALS 順序），供鏈結呼叫。
static OLD: [AtomicUsize; 3] = [AtomicUsize::new(0), AtomicUsize::new(0), AtomicUsize::new(0)];

fn write_stdout(bytes: &[u8]) {
    // SAFETY: write(2) 為 async-signal-safe；失敗（終端已關）忽略。
    unsafe { libc::write(libc::STDOUT_FILENO, bytes.as_ptr() as *const _, bytes.len()) };
}

/// 目前是否在 raw。
pub fn is_raw() -> bool {
    RAW.load(Ordering::SeqCst)
}

/// stdin 進入 raw 並啟用 bracketed paste；第一次進入時記下原 termios 並安裝還原 hook。
/// 失敗回 false（維持原狀）。
pub fn enter_raw() -> bool {
    if is_raw() {
        return true;
    }
    let mut cur: libc::termios = unsafe { std::mem::zeroed() };
    // SAFETY: tcgetattr 寫入本地 termios。
    if unsafe { libc::tcgetattr(libc::STDIN_FILENO, &mut cur) } != 0 {
        return false;
    }
    let orig = *ORIG.get_or_init(|| cur);
    let mut raw = orig;
    raw.c_lflag &= !(libc::ICANON | libc::ECHO | libc::ISIG | libc::IEXTEN);
    raw.c_iflag &= !(libc::IXON | libc::ICRNL);
    raw.c_cc[libc::VMIN] = 1;
    raw.c_cc[libc::VTIME] = 0;
    HOOKS.call_once(install_hooks);
    // SAFETY: 以完整初始化的 termios 設定 stdin。
    if unsafe { libc::tcsetattr(libc::STDIN_FILENO, libc::TCSANOW, &raw) } != 0 {
        return false;
    }
    RAW.store(true, Ordering::SeqCst);
    write_stdout(PASTE_ON);
    true
}

/// 還原進入前的 termios 並關閉 bracketed paste；不在 raw 時不動作。
/// 只呼叫 async-signal-safe 函式。
pub fn restore() {
    if RAW.swap(false, Ordering::SeqCst) {
        if let Some(t) = ORIG.get() {
            // SAFETY: tcsetattr 為 async-signal-safe。
            unsafe { libc::tcsetattr(libc::STDIN_FILENO, libc::TCSANOW, t) };
        }
        write_stdout(PASTE_OFF);
    }
}

extern "C" fn at_exit() {
    restore();
}

extern "C" fn on_signal(sig: libc::c_int) {
    restore();
    let old = SIGNALS
        .iter()
        .position(|&s| s == sig)
        .map(|i| OLD[i].load(Ordering::SeqCst))
        .unwrap_or(libc::SIG_DFL);
    if old != libc::SIG_DFL && old != libc::SIG_IGN {
        // SAFETY: old 是先前以 sigaction 安裝的一般 handler（例：MCP 子程序清理，會自行 re-raise）。
        let f: extern "C" fn(libc::c_int) = unsafe { std::mem::transmute(old) };
        f(sig);
        return;
    }
    // 之後才安裝的 MCP handler 會因本 handler 已存在而略過，這裡代為清理。
    oh_my_moda_mcp::shutdown_all();
    // SAFETY: 回到預設動作並重送，結束狀態與未安裝時相同。
    unsafe {
        libc::signal(sig, libc::SIG_DFL);
        libc::raise(sig);
    }
}

fn install_hooks() {
    // SAFETY: 以 atexit 登記一般 extern "C" fn。
    unsafe { libc::atexit(at_exit) };
    let prev = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        restore();
        prev(info);
    }));
    for (i, &sig) in SIGNALS.iter().enumerate() {
        // SAFETY: 先查詢現有動作；忽略（SIG_IGN，例：nohup）的訊號不接管。
        unsafe {
            let mut old: libc::sigaction = std::mem::zeroed();
            if libc::sigaction(sig, std::ptr::null(), &mut old) != 0 || old.sa_sigaction == libc::SIG_IGN {
                continue;
            }
            OLD[i].store(old.sa_sigaction, Ordering::SeqCst);
            let mut new: libc::sigaction = std::mem::zeroed();
            new.sa_sigaction = on_signal as extern "C" fn(libc::c_int) as libc::sighandler_t;
            libc::sigemptyset(&mut new.sa_mask);
            libc::sigaction(sig, &new, std::ptr::null_mut());
        }
    }
}
