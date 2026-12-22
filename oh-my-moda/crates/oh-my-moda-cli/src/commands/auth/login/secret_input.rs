//! TTY 下不回顯讀取金鑰（SA-064／AC-064-05）。
//!
//! 在呼叫端執行緒以 `poll` 短間隔等待 stdin，每輪檢查 SIGINT 旗標與逾時，可讀時才 `read`；
//! 不另開讀取執行緒，因此任何結束路徑都不會留下仍在讀 stdin 的執行緒。
//! 不可改回 `Stdin::read_line`：它遇到 EINTR 會自動重試，Ctrl-C 無法中斷。

use super::ReadResult;
use std::time::Duration;

/// 印出提示並讀取一行金鑰。回傳前終端回顯與 SIGINT 處置都已還原。
#[cfg(unix)]
pub(super) fn read_secret(prompt: &str, timeout: Duration) -> ReadResult {
    let result = imp::read_secret(libc::STDIN_FILENO, timeout, || {
        eprint!("{prompt}");
    });
    eprintln!(); // 回顯關閉時 Enter 不換行，補上換行
    result
}

/// 非 Unix 平台：無終端訊號與回顯控制，於子執行緒讀一行並等待逾時。
#[cfg(not(unix))]
pub(super) fn read_secret(prompt: &str, timeout: Duration) -> ReadResult {
    use std::io::{self, Write};
    use std::sync::mpsc;

    eprint!("{prompt}");
    let _ = io::stderr().flush();
    let (tx, rx) = mpsc::channel();
    let _ = std::thread::spawn(move || {
        let mut buf = String::new();
        let _ = io::stdin().read_line(&mut buf);
        let line = buf.trim_end_matches(['\n', '\r']).to_string();
        eprintln!();
        let _ = tx.send(line);
    });
    match rx.recv_timeout(timeout) {
        Ok(key) if key.is_empty() => ReadResult::Empty,
        Ok(key) => ReadResult::Key(key),
        Err(_) => ReadResult::TimedOut,
    }
}

#[cfg(unix)]
mod imp {
    use super::ReadResult;
    use std::io;
    use std::os::fd::RawFd;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::{Duration, Instant};

    /// 訊號可能送到其他執行緒而不會中斷 `poll`，所以每隔這段時間主動檢查旗標。
    const POLL_INTERVAL: Duration = Duration::from_millis(100);

    static SIGINT_RECEIVED: AtomicBool = AtomicBool::new(false);

    extern "C" fn on_sigint(_signo: libc::c_int) {
        SIGINT_RECEIVED.store(true, Ordering::SeqCst);
    }

    /// 接管 SIGINT（只設旗標）；Drop 時還原原處置。
    struct SigintGuard {
        old: libc::sigaction,
    }

    impl SigintGuard {
        fn install() -> Option<Self> {
            SIGINT_RECEIVED.store(false, Ordering::SeqCst);
            // SAFETY: sigaction 以零初始化後填入；處理函式只寫入 atomic，為 async-signal-safe。
            unsafe {
                let mut old: libc::sigaction = std::mem::zeroed();
                let mut new: libc::sigaction = std::mem::zeroed();
                new.sa_sigaction = on_sigint as *const () as libc::sighandler_t;
                libc::sigemptyset(&mut new.sa_mask);
                (libc::sigaction(libc::SIGINT, &new, &mut old) == 0).then_some(Self { old })
            }
        }
    }

    impl Drop for SigintGuard {
        fn drop(&mut self) {
            // SAFETY: old 由 install 時的 sigaction 填入。
            unsafe {
                libc::sigaction(libc::SIGINT, &self.old, std::ptr::null_mut());
            }
        }
    }

    /// 關閉終端回顯；Drop 時還原。fd 不是終端時不動作。
    struct EchoGuard {
        fd: RawFd,
        old: libc::termios,
    }

    impl EchoGuard {
        fn disable(fd: RawFd) -> Option<Self> {
            // SAFETY: termios 以零初始化後由 tcgetattr 填入，失敗即不使用。
            unsafe {
                let mut old: libc::termios = std::mem::zeroed();
                if libc::tcgetattr(fd, &mut old) != 0 {
                    return None;
                }
                let mut new = old;
                new.c_lflag &= !libc::ECHO;
                libc::tcsetattr(fd, libc::TCSANOW, &new);
                Some(Self { fd, old })
            }
        }
    }

    impl Drop for EchoGuard {
        fn drop(&mut self) {
            // SAFETY: old 由 disable 時的 tcgetattr 填入。
            unsafe {
                libc::tcsetattr(self.fd, libc::TCSANOW, &self.old);
            }
        }
    }

    /// `show_prompt` 在接管訊號、關閉回顯之後才呼叫：使用者看到提示時，Ctrl-C 必定有效。
    pub(super) fn read_secret(
        fd: RawFd,
        timeout: Duration,
        show_prompt: impl FnOnce(),
    ) -> ReadResult {
        // Drop 順序與宣告相反：先還原回顯，再還原 SIGINT，避免中間被訊號終止而停在不回顯。
        let sigint = SigintGuard::install();
        let echo = EchoGuard::disable(fd);
        show_prompt();
        let result = read_line(fd, timeout);
        drop(echo);
        drop(sigint);

        // 最後一步再檢查：處置已還原，此後的 Ctrl-C 會直接終止行程，沒有漏接的空窗。
        let result = if SIGINT_RECEIVED.load(Ordering::SeqCst) {
            ReadResult::Interrupted
        } else {
            result
        };
        if !matches!(result, ReadResult::Key(_)) {
            // 丟棄尚未讀取的輸入，避免貼上一半的金鑰流到使用者的 shell。
            // SAFETY: 只對呼叫端持有的 fd 操作；不是終端時回錯誤，無副作用。
            unsafe {
                libc::tcflush(fd, libc::TCIFLUSH);
            }
        }
        result
    }

    /// 讀到換行或 EOF 為止；讀取錯誤與非 UTF-8 內容視為沒有輸入。
    fn read_line(fd: RawFd, timeout: Duration) -> ReadResult {
        let deadline = Instant::now() + timeout;
        let mut line: Vec<u8> = Vec::new();
        while !line.contains(&b'\n') {
            if SIGINT_RECEIVED.load(Ordering::SeqCst) {
                return ReadResult::Interrupted;
            }
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return ReadResult::TimedOut;
            }
            match poll_readable(fd, remaining.min(POLL_INTERVAL)) {
                Ok(true) => {}
                Ok(false) => continue,
                Err(_) => return ReadResult::Empty,
            }
            let mut buf = [0u8; 4096];
            // SAFETY: buf 在呼叫期間有效，長度即其大小。
            let n = unsafe { libc::read(fd, buf.as_mut_ptr().cast(), buf.len()) };
            match n {
                0 => break,
                n if n > 0 => line.extend_from_slice(&buf[..n as usize]),
                _ if is_transient(&io::Error::last_os_error()) => {}
                _ => return ReadResult::Empty,
            }
        }
        let first = line.split(|b| *b == b'\n').next().unwrap_or_default();
        match std::str::from_utf8(first) {
            Ok(key) if !key.trim().is_empty() => {
                ReadResult::Key(key.trim_end_matches('\r').to_string())
            }
            _ => ReadResult::Empty,
        }
    }

    /// 等待 fd 可讀（含 EOF／掛斷，由後續 read 判定）；逾時或被訊號中斷回 `false`。
    fn poll_readable(fd: RawFd, wait: Duration) -> io::Result<bool> {
        let mut pfd = libc::pollfd {
            fd,
            events: libc::POLLIN,
            revents: 0,
        };
        // 不足 1 ms 進位為 1，避免逾時前空轉。
        let ms = wait.as_millis().max(1) as libc::c_int;
        // SAFETY: pfd 在呼叫期間有效，數量為 1。
        match unsafe { libc::poll(&mut pfd, 1, ms) } {
            n if n >= 0 => Ok(n > 0),
            _ => {
                let err = io::Error::last_os_error();
                if is_transient(&err) { Ok(false) } else { Err(err) }
            }
        }
    }

    fn is_transient(err: &io::Error) -> bool {
        matches!(
            err.kind(),
            io::ErrorKind::Interrupted | io::ErrorKind::WouldBlock
        )
    }
}

#[cfg(all(test, unix))]
mod tests;
