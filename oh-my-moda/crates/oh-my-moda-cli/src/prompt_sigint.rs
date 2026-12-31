//! 互動提示列上的 Ctrl+C（SA-074／REQ-016 FR-016-03，對標 Claude Code）。
//!
//! 只在「TTY 提示列等待輸入」期間接管 SIGINT（turn 期間由 `turn_interrupt` 接管）：
//! - 第 1 次：印 `Press Ctrl-C again to exit`，終端行規已丟棄本行已打的字，回到提示列。
//! - 第 2 次：把 stdin 換成 `/dev/null`，阻塞中的讀取（EINTR 後重讀）得到 EOF，
//!   走互動迴圈的正常結束路徑（`Goodbye!`、還原 bracketed paste、atexit 清理），rc 0。
//! - 第 3 次以上（訊號落在非讀取執行緒、第 2 次未喚醒讀取時的保險）：`_exit(0)`。
//!
//! 提交任何一行即歸零計數。訊號處理函式只用 async-signal-safe 呼叫（write／dup2／_exit）。

/// 第 `presses` 次 Ctrl+C（從 1 起算）對應的動作。
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Action {
    Hint,
    Exit,
    ForceExit,
}

pub(crate) fn action_for(presses: u32) -> Action {
    match presses {
        0 | 1 => Action::Hint,
        2 => Action::Exit,
        _ => Action::ForceExit,
    }
}

#[cfg(unix)]
mod imp {
    use super::{action_for, Action};
    use oh_my_moda_cli::bottom_bar;
    use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU32, Ordering};

    static PRESSES: AtomicU32 = AtomicU32::new(0);
    /// 固定底部區模式：提示由讀鍵迴圈印在對話區（SA-210），處理函式只設旗標。
    static HINT_PENDING: AtomicBool = AtomicBool::new(false);
    static NULL_FD: AtomicI32 = AtomicI32::new(-1);
    /// 底部區輸入列有內容（讀鍵迴圈每次更新時設定）。
    static HAS_INPUT: AtomicBool = AtomicBool::new(false);
    /// 有內容時按 Ctrl+C：待清空輸入列，不計入結束次數（AC-285-06）。
    static CLEAR_PENDING: AtomicBool = AtomicBool::new(false);

    const HINT: &[u8] = b"\r\nPress Ctrl-C again to exit\r\n> ";

    extern "C" fn on_sigint(_sig: libc::c_int) {
        if bottom_bar::active() && HAS_INPUT.load(Ordering::SeqCst) {
            CLEAR_PENDING.store(true, Ordering::SeqCst);
            return;
        }
        let n = PRESSES.fetch_add(1, Ordering::SeqCst).saturating_add(1);
        // SAFETY: write／dup2／_exit 皆為 async-signal-safe。
        unsafe {
            match action_for(n) {
                Action::Hint if bottom_bar::active() => HINT_PENDING.store(true, Ordering::SeqCst),
                Action::Hint => {
                    libc::write(libc::STDOUT_FILENO, HINT.as_ptr() as *const _, HINT.len());
                }
                Action::Exit => {
                    let fd = NULL_FD.load(Ordering::SeqCst);
                    if fd >= 0 {
                        libc::dup2(fd, libc::STDIN_FILENO);
                    } else {
                        bottom_bar::emergency_restore(); // 與 ForceExit 相同：退出前還原終端
                        oh_my_moda_hooks::kill_live_trees(); // _exit 不執行 atexit
                        libc::_exit(0);
                    }
                }
                Action::ForceExit => {
                    bottom_bar::emergency_restore();
                    libc::write(libc::STDOUT_FILENO, b"\r\n".as_ptr() as *const _, 2);
                    oh_my_moda_hooks::kill_live_trees();
                    libc::_exit(0);
                }
            }
        }
    }

    /// 提示列讀取期間的 SIGINT 接管；Drop 時還原原處置。
    pub(crate) struct PromptSigint {
        old: libc::sigaction,
    }

    impl PromptSigint {
        /// `enabled`＝stdin 為 TTY 的互動提示列；否則不接管（保持原處置）。
        pub(crate) fn install(enabled: bool) -> Option<Self> {
            if !enabled {
                return None;
            }
            // SAFETY: 開 /dev/null（只開一次）；sigaction 以零初始化後填入，舊處置存回供 Drop 還原。
            unsafe {
                if NULL_FD.load(Ordering::SeqCst) < 0 {
                    let fd = libc::open(c"/dev/null".as_ptr(), libc::O_RDONLY | libc::O_CLOEXEC);
                    NULL_FD.store(fd, Ordering::SeqCst);
                }
                let mut action: libc::sigaction = std::mem::zeroed();
                action.sa_sigaction = on_sigint as *const () as libc::sighandler_t;
                libc::sigemptyset(&mut action.sa_mask);
                let mut old: libc::sigaction = std::mem::zeroed();
                if libc::sigaction(libc::SIGINT, &action, &mut old) != 0 {
                    return None;
                }
                Some(Self { old })
            }
        }
    }

    impl Drop for PromptSigint {
        fn drop(&mut self) {
            // SAFETY: 還原 install() 時保存的處置。
            unsafe {
                libc::sigaction(libc::SIGINT, &self.old, std::ptr::null_mut());
            }
        }
    }

    /// 使用者提交了一行：Ctrl+C 計數歸零。
    pub(crate) fn reset() {
        PRESSES.store(0, Ordering::SeqCst);
    }

    /// 目前的 Ctrl+C 計數。
    pub(crate) fn presses() -> u32 {
        PRESSES.load(Ordering::SeqCst)
    }

    /// 取出「剛按下第一次 Ctrl+C」旗標。
    pub(crate) fn take_hint() -> bool {
        HINT_PENDING.swap(false, Ordering::SeqCst)
    }

    /// 底部區輸入列是否有內容（影響下一次 Ctrl+C 的語意）。
    pub(crate) fn set_has_input(has: bool) {
        HAS_INPUT.store(has, Ordering::SeqCst);
    }

    /// 取出「清空輸入列」旗標。
    pub(crate) fn take_clear() -> bool {
        CLEAR_PENDING.swap(false, Ordering::SeqCst)
    }
}

#[cfg(not(unix))]
mod imp {
    pub(crate) struct PromptSigint;

    impl PromptSigint {
        pub(crate) fn install(_enabled: bool) -> Option<Self> {
            None
        }
    }

    pub(crate) fn reset() {}

    pub(crate) fn presses() -> u32 {
        0
    }

    pub(crate) fn take_hint() -> bool {
        false
    }

    pub(crate) fn set_has_input(_has: bool) {}

    pub(crate) fn take_clear() -> bool {
        false
    }
}

pub(crate) use imp::{presses, reset, set_has_input, take_clear, take_hint, PromptSigint};

#[cfg(test)]
mod tests;
