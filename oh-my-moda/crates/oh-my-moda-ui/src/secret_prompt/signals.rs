//! 不回顯期間的訊號處置；結束時還原。處理函式只用原子變數與 async-signal-safe 呼叫。
//!
//! - SIGINT：只設旗標，由讀取端取消。
//! - SIGTERM、SIGHUP、SIGQUIT：丟棄還沒讀的輸入、還原終端，再依原處置處理。
//! - SIGTSTP（Ctrl+Z）：還原終端後停下；回前景時重新關閉回顯。

use std::os::fd::RawFd;
use std::ptr::null_mut;
use std::sync::atomic::{AtomicBool, AtomicPtr, Ordering};

const TERMINATING: [libc::c_int; 3] = [libc::SIGTERM, libc::SIGHUP, libc::SIGQUIT];

static INTERRUPTED: AtomicBool = AtomicBool::new(false);
static ACTIVE: AtomicPtr<Saved> = AtomicPtr::new(null_mut());

/// 處理函式需要的資料。
struct Saved {
    fd: RawFd,
    shown: libc::termios,
    hidden: libc::termios,
    /// 接管前的處置。
    old: Vec<(libc::c_int, libc::sigaction)>,
}

impl Saved {
    fn old(&self, sig: libc::c_int) -> Option<&libc::sigaction> {
        self.old.iter().find(|(s, _)| *s == sig).map(|(_, action)| action)
    }
}

/// 開啟之後是否按過 Ctrl+C。
pub(super) fn interrupted() -> bool {
    INTERRUPTED.load(Ordering::SeqCst)
}

fn active() -> Option<&'static Saved> {
    // SAFETY: 指標為空，或指向刻意不釋放的 Saved。
    unsafe { ACTIVE.load(Ordering::SeqCst).as_ref() }
}

extern "C" fn on_interrupt(_sig: libc::c_int) {
    INTERRUPTED.store(true, Ordering::SeqCst);
}

extern "C" fn on_terminate(sig: libc::c_int) {
    let Some(saved) = active() else { return };
    let Some(old) = saved.old(sig) else { return };
    // SAFETY: 皆為 async-signal-safe；處理函式返回後，訊號依原處置送達。
    unsafe {
        libc::tcflush(saved.fd, libc::TCIFLUSH);
        libc::tcsetattr(saved.fd, libc::TCSANOW, &saved.shown);
        libc::sigaction(sig, old, null_mut());
        libc::raise(sig);
    }
}

extern "C" fn on_suspend(sig: libc::c_int) {
    let Some(saved) = active() else { return };
    let Some(old) = saved.old(sig) else { return };
    // SAFETY: 同上。原處置若是函式，為單一參數的處理函式（沒有 SA_SIGINFO）。
    unsafe {
        libc::tcsetattr(saved.fd, libc::TCSANOW, &saved.shown);
        if old.sa_sigaction == libc::SIG_DFL || old.sa_flags & libc::SA_SIGINFO != 0 {
            libc::raise(libc::SIGSTOP);
        } else {
            let handler: extern "C" fn(libc::c_int) = std::mem::transmute(old.sa_sigaction);
            handler(sig); // 固定底部區的處理函式：清掉底部區並停下
        }
        libc::tcsetattr(saved.fd, libc::TCSANOW, &saved.hidden);
    }
}

/// 接管中的訊號；Drop 時還原。
pub(super) struct Signals(&'static Saved);

impl Signals {
    pub(super) fn install(fd: RawFd, shown: libc::termios, hidden: libc::termios) -> Self {
        INTERRUPTED.store(false, Ordering::SeqCst);
        let handlers = [(libc::SIGINT, on_interrupt as extern "C" fn(libc::c_int)), (libc::SIGTSTP, on_suspend)]
            .into_iter()
            .chain(TERMINATING.map(|sig| (sig, on_terminate as extern "C" fn(libc::c_int))));
        // 原本就忽略的訊號（例如 nohup）不接管；Ctrl+C 一律用來取消。
        let handlers: Vec<_> = handlers
            .filter_map(|(sig, handler)| Some((sig, handler, disposition(sig)?)))
            .filter(|(sig, _, old)| *sig == libc::SIGINT || old.sa_sigaction != libc::SIG_IGN)
            .collect();
        let old = handlers.iter().map(|(sig, _, old)| (*sig, *old)).collect();
        // 不釋放：其他執行緒上的處理函式可能還在使用。每次登入只有幾百位元組。
        let saved: &'static Saved = Box::leak(Box::new(Saved { fd, shown, hidden, old }));
        ACTIVE.store(std::ptr::from_ref(saved).cast_mut(), Ordering::SeqCst);
        for (sig, handler, _) in handlers {
            // SAFETY: sigaction 以零初始化後填入處理函式。
            unsafe {
                let mut new: libc::sigaction = std::mem::zeroed();
                new.sa_sigaction = handler as *const () as libc::sighandler_t;
                libc::sigemptyset(&mut new.sa_mask);
                libc::sigaction(sig, &new, null_mut());
            }
        }
        Self(saved)
    }

    /// 還原 Ctrl+Z 的處置；須在還原終端之前呼叫，否則回前景時會再次關閉回顯。
    pub(super) fn release_suspend(&mut self) {
        restore(self.0, |sig| sig == libc::SIGTSTP);
    }
}

impl Drop for Signals {
    fn drop(&mut self) {
        restore(self.0, |sig| sig != libc::SIGTSTP);
        ACTIVE.store(null_mut(), Ordering::SeqCst);
    }
}

fn restore(saved: &Saved, which: impl Fn(libc::c_int) -> bool) {
    for (sig, old) in saved.old.iter().filter(|(sig, _)| which(*sig)) {
        // SAFETY: old 由 disposition 取得。
        unsafe { libc::sigaction(*sig, old, null_mut()) };
    }
}

fn disposition(sig: libc::c_int) -> Option<libc::sigaction> {
    // SAFETY: 只查詢目前處置，不變更。
    unsafe {
        let mut old: libc::sigaction = std::mem::zeroed();
        (libc::sigaction(sig, std::ptr::null(), &mut old) == 0).then_some(old)
    }
}
