//! 以行程內 PTY 驗證逾時、panic 與「取消優先於已讀到的內容」；逾時秒數由參數注入。

use super::super::ReadResult;
use super::read_key;
use oh_my_moda_ui::secret_prompt::{Ask, SecretPrompt};
use std::fs::File;
use std::io::Write;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd, RawFd};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

const LONG: Duration = Duration::from_secs(30);

/// 寫出提示的當下執行一次 `F`。
struct OnPrompt<F>(Option<F>);

impl<F: FnOnce()> Write for OnPrompt<F> {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        if let Some(run) = self.0.take() {
            run();
        }
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// 讀取一行金鑰；返回時終端與 SIGINT 都已還原。
fn read_secret(fd: RawFd, timeout: Duration, on_prompt: impl FnOnce()) -> ReadResult {
    let mut prompt = SecretPrompt::open_on(fd, timeout).expect("關閉回顯");
    let result = read_key(&mut prompt, &mut OnPrompt(Some(on_prompt)), "提示");
    if matches!(result, ReadResult::Key(_)) {
        prompt.accept();
    }
    result
}

/// SIGINT 處置與旗標為整個行程共用，測試須逐一執行。
fn serial() -> MutexGuard<'static, ()> {
    static LOCK: Mutex<()> = Mutex::new(());
    LOCK.lock().unwrap_or_else(PoisonError::into_inner)
}

fn open_pty() -> (File, OwnedFd) {
    let (mut master, mut slave) = (-1, -1);
    // SAFETY: openpty 成功後兩個 fd 立即交由 File／OwnedFd 擁有。
    unsafe {
        let rc = libc::openpty(
            &mut master,
            &mut slave,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        );
        assert_eq!(rc, 0, "openpty failed");
        (File::from_raw_fd(master), OwnedFd::from_raw_fd(slave))
    }
}

fn echo_on(slave: &OwnedFd) -> bool {
    // SAFETY: termios 以零初始化後由 tcgetattr 填入。
    unsafe {
        let mut t: libc::termios = std::mem::zeroed();
        assert_eq!(libc::tcgetattr(slave.as_raw_fd(), &mut t), 0);
        t.c_lflag & libc::ECHO != 0
    }
}

fn readable(slave: &OwnedFd, wait_ms: i32) -> bool {
    let mut pfd = libc::pollfd {
        fd: slave.as_raw_fd(),
        events: libc::POLLIN,
        revents: 0,
    };
    // SAFETY: pfd 在呼叫期間有效，數量為 1。
    unsafe { libc::poll(&mut pfd, 1, wait_ms) > 0 }
}

fn sigint_handler() -> libc::sighandler_t {
    // SAFETY: 只查詢目前處置，不變更。
    unsafe {
        let mut cur: libc::sigaction = std::mem::zeroed();
        assert_eq!(
            libc::sigaction(libc::SIGINT, std::ptr::null(), &mut cur),
            0
        );
        cur.sa_sigaction
    }
}

#[test]
fn timeout_restores_echo_and_sigint() {
    let _serial = serial();
    let (_master, slave) = open_pty();
    let before = sigint_handler();
    let start = Instant::now();
    let result = read_secret(slave.as_raw_fd(), Duration::from_millis(300), || {
        assert!(!echo_on(&slave), "等待輸入時回顯應關閉");
        assert_ne!(sigint_handler(), before, "等待輸入時應接管 SIGINT");
    });
    assert_eq!(result, ReadResult::TimedOut);
    assert!(start.elapsed() >= Duration::from_millis(300));
    assert!(echo_on(&slave), "逾時後回顯未還原");
    assert_eq!(sigint_handler(), before, "逾時後 SIGINT 處置未還原");
}

#[test]
fn sigint_wins_over_complete_line_and_discards_it() {
    let _serial = serial();
    let (mut master, slave) = open_pty();
    let result = read_secret(slave.as_raw_fd(), LONG, || {
        master.write_all(b"sk-fake-sa064\n").unwrap();
        assert!(readable(&slave, 5000), "整行金鑰應已可讀");
        // SAFETY: SIGINT 已由 read_secret 接管，只會設旗標。
        unsafe { libc::raise(libc::SIGINT) };
    });
    assert_eq!(result, ReadResult::Interrupted);
    assert!(echo_on(&slave), "取消後回顯未還原");
    assert!(!readable(&slave, 0), "未讀取的金鑰應已丟棄");
}

#[test]
fn stale_sigint_flag_does_not_cancel_next_read() {
    let _serial = serial();
    let (mut master, slave) = open_pty();
    // SAFETY: 同上。
    let first = read_secret(slave.as_raw_fd(), LONG, || unsafe {
        libc::raise(libc::SIGINT);
    });
    assert_eq!(first, ReadResult::Interrupted);
    let second = read_secret(slave.as_raw_fd(), LONG, || {
        master.write_all(b"sk-fake-sa064\n").unwrap();
    });
    assert_eq!(second, ReadResult::Key("sk-fake-sa064".to_string()));
}

#[test]
fn panic_restores_echo_and_sigint() {
    let _serial = serial();
    let (_master, slave) = open_pty();
    let before = sigint_handler();
    let outcome = std::panic::catch_unwind(|| {
        read_secret(slave.as_raw_fd(), LONG, || panic!("測試用 panic"))
    });
    assert!(outcome.is_err());
    assert!(echo_on(&slave), "panic 後回顯未還原");
    assert_eq!(sigint_handler(), before, "panic 後 SIGINT 處置未還原");
}
