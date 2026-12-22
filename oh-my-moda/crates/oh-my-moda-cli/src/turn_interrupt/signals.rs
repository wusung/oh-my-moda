//! turn 期間暫時接管 SIGINT／SIGTERM，turn 結束後還原原處置（SA-118）。
//!
//! 不用 `tokio::signal`：其註冊無法撤銷，會讓提示列上的 Ctrl+C 也不再結束 ommd。
//! 訊號處理函式只設定原子旗標（async-signal-safe），由 `take()` 輪詢。

use oh_my_moda_hooks::InterruptSource;

#[cfg(unix)]
mod imp {
    use std::sync::atomic::{AtomicBool, Ordering};

    static SIGINT_HIT: AtomicBool = AtomicBool::new(false);
    static SIGTERM_HIT: AtomicBool = AtomicBool::new(false);

    extern "C" fn on_signal(sig: libc::c_int) {
        if sig == libc::SIGINT {
            SIGINT_HIT.store(true, Ordering::SeqCst);
        } else {
            SIGTERM_HIT.store(true, Ordering::SeqCst);
        }
    }

    pub(crate) struct SignalTrap {
        old_int: libc::sigaction,
        old_term: libc::sigaction,
    }

    impl SignalTrap {
        pub(crate) fn install() -> Option<Self> {
            SIGINT_HIT.store(false, Ordering::SeqCst);
            SIGTERM_HIT.store(false, Ordering::SeqCst);
            // SAFETY: sigaction 以零初始化後填入處理函式；舊處置存回供 Drop 還原。
            unsafe {
                let mut action: libc::sigaction = std::mem::zeroed();
                action.sa_sigaction = on_signal as *const () as libc::sighandler_t;
                libc::sigemptyset(&mut action.sa_mask);
                let mut old_int: libc::sigaction = std::mem::zeroed();
                let mut old_term: libc::sigaction = std::mem::zeroed();
                if libc::sigaction(libc::SIGINT, &action, &mut old_int) != 0 {
                    return None;
                }
                if libc::sigaction(libc::SIGTERM, &action, &mut old_term) != 0 {
                    libc::sigaction(libc::SIGINT, &old_int, std::ptr::null_mut());
                    return None;
                }
                Some(Self { old_int, old_term })
            }
        }
    }

    impl Drop for SignalTrap {
        fn drop(&mut self) {
            // SAFETY: 還原 install() 時保存的處置。
            unsafe {
                libc::sigaction(libc::SIGINT, &self.old_int, std::ptr::null_mut());
                libc::sigaction(libc::SIGTERM, &self.old_term, std::ptr::null_mut());
            }
        }
    }

    /// 以還原後的處置重送訊號（預設處置＝結束行程）。
    ///
    /// 原處置是忽略時改為預設處置：非互動 shell 以 `ommd … &` 啟動時會繼承忽略 SIGINT，
    /// 照原處置重送不會有作用，行程會以一般結束碼離開（D-156）。
    pub(crate) fn raise(sig: i32) {
        // SAFETY: sigaction 只讀寫本行程的處置；raise 只對本行程送訊號。
        unsafe {
            let mut current: libc::sigaction = std::mem::zeroed();
            if libc::sigaction(sig, std::ptr::null(), &mut current) == 0 && current.sa_sigaction == libc::SIG_IGN {
                libc::signal(sig, libc::SIG_DFL);
            }
            libc::raise(sig);
        }
    }

    pub(crate) fn take_signal() -> Option<i32> {
        if take_int() {
            return Some(libc::SIGINT);
        }
        take_term().then_some(libc::SIGTERM)
    }

    pub(crate) fn take_int() -> bool {
        SIGINT_HIT.swap(false, Ordering::SeqCst)
    }

    pub(crate) fn take_term() -> bool {
        SIGTERM_HIT.swap(false, Ordering::SeqCst)
    }
}

#[cfg(not(unix))]
mod imp {
    pub(crate) struct SignalTrap;
    impl SignalTrap {
        pub(crate) fn install() -> Option<Self> {
            None
        }
    }
    pub(crate) fn raise(_sig: i32) {}
    pub(crate) fn take_signal() -> Option<i32> {
        None
    }
    pub(crate) fn take_int() -> bool {
        false
    }
    pub(crate) fn take_term() -> bool {
        false
    }
}

pub(crate) use imp::{SignalTrap, raise, take_signal};

/// 等到下一個 SIGINT／SIGTERM，回傳訊號編號。
pub(crate) async fn wait() -> i32 {
    loop {
        if let Some(sig) = imp::take_signal() {
            return sig;
        }
        tokio::time::sleep(super::POLL).await;
    }
}

/// 取出已收到的訊號（SIGINT → person／signal；SIGTERM → system／shutdown）。
pub(crate) fn take() -> Option<InterruptSource> {
    if imp::take_int() {
        return Some(InterruptSource::Person { channel: Some("signal".to_string()) });
    }
    if imp::take_term() {
        return Some(InterruptSource::System { reason: "shutdown".to_string() });
    }
    None
}
