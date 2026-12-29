//! turn 期間暫時接管 SIGINT／SIGTERM／SIGHUP，turn 結束後還原原處置（SA-118、D-188）。
//!
//! 不用 `tokio::signal`：其註冊無法撤銷，會讓提示列上的 Ctrl+C 也不再結束 ommd。
//! 訊號處理函式只設定原子旗標（async-signal-safe），由 [`take`] 輪詢。

use super::Stopped;

#[cfg(unix)]
mod imp {
    use std::sync::atomic::{AtomicBool, Ordering};

    /// 第一個是中斷 turn 的訊號，其餘要求 ommd 結束。
    const SIGNALS: [libc::c_int; 3] = [libc::SIGINT, libc::SIGTERM, libc::SIGHUP];
    static HITS: [AtomicBool; 3] = [const { AtomicBool::new(false) }; 3];

    extern "C" fn on_signal(sig: libc::c_int) {
        if let Some(i) = SIGNALS.iter().position(|s| *s == sig) {
            HITS[i].store(true, Ordering::SeqCst);
        }
    }

    /// 已接管的訊號與原處置。
    pub(crate) struct SignalTrap(Vec<(libc::c_int, libc::sigaction)>);

    impl SignalTrap {
        pub(crate) fn install() -> Option<Self> {
            HITS.iter().for_each(|hit| hit.store(false, Ordering::SeqCst));
            let mut trap = Self(Vec::with_capacity(SIGNALS.len()));
            for sig in SIGNALS {
                // SAFETY: sigaction 以零初始化後填入處理函式；舊處置存回供 Drop 還原。
                unsafe {
                    let mut old: libc::sigaction = std::mem::zeroed();
                    // `nohup` 啟動時忽略 SIGHUP：維持忽略。
                    if sig == libc::SIGHUP
                        && libc::sigaction(sig, std::ptr::null(), &mut old) == 0
                        && old.sa_sigaction == libc::SIG_IGN
                    {
                        continue;
                    }
                    let mut action: libc::sigaction = std::mem::zeroed();
                    action.sa_sigaction = on_signal as *const () as libc::sighandler_t;
                    libc::sigemptyset(&mut action.sa_mask);
                    if libc::sigaction(sig, &action, &mut old) != 0 {
                        return None; // 已接管的由 Drop 還原
                    }
                    trap.0.push((sig, old));
                }
            }
            Some(trap)
        }
    }

    impl Drop for SignalTrap {
        fn drop(&mut self) {
            for (sig, old) in &self.0 {
                // SAFETY: 還原 install() 時保存的處置。
                unsafe { libc::sigaction(*sig, old, std::ptr::null_mut()) };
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

    /// 終端已關閉（SIGHUP）時，寫入標準輸出會失敗而 panic；改寫到 `/dev/null`，收尾才能做完。
    pub(crate) fn detach_closed_terminal() {
        for fd in [libc::STDOUT_FILENO, libc::STDERR_FILENO] {
            // SAFETY: 只查詢與替換本行程的標準輸出、標準錯誤；路徑是有效的 C 字串。
            unsafe {
                if libc::isatty(fd) == 1 || std::io::Error::last_os_error().raw_os_error() != Some(libc::EIO) {
                    continue;
                }
                let null = libc::open(c"/dev/null".as_ptr(), libc::O_WRONLY | libc::O_CLOEXEC);
                if null >= 0 {
                    libc::dup2(null, fd);
                    libc::close(null);
                }
            }
        }
    }

    pub(crate) fn take_int() -> bool {
        HITS[0].swap(false, Ordering::SeqCst)
    }

    /// 要求 ommd 結束的訊號。
    pub(crate) fn take_end() -> Option<i32> {
        (1..SIGNALS.len()).find(|&i| HITS[i].swap(false, Ordering::SeqCst)).map(|i| SIGNALS[i])
    }

    pub(crate) fn take_signal() -> Option<i32> {
        take_end().or_else(|| take_int().then_some(libc::SIGINT))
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
    pub(crate) fn detach_closed_terminal() {}
    pub(crate) fn take_signal() -> Option<i32> {
        None
    }
    pub(crate) fn take_int() -> bool {
        false
    }
    pub(crate) fn take_end() -> Option<i32> {
        None
    }
}

pub(crate) use imp::{SignalTrap, detach_closed_terminal, raise, take_signal};

/// 等到下一個接管的訊號，回傳訊號編號。
pub(crate) async fn wait() -> i32 {
    loop {
        if let Some(sig) = imp::take_signal() {
            return sig;
        }
        tokio::time::sleep(super::POLL).await;
    }
}

/// 取出已收到的訊號：SIGINT 中斷 turn；SIGTERM、SIGHUP 結束 ommd，兩者同時到達時以結束為準。
pub(super) fn take() -> Option<Stopped> {
    if let Some(sig) = imp::take_end() {
        return Some(Stopped::Exit(sig));
    }
    imp::take_int().then(|| Stopped::By(super::by_user("signal")))
}
