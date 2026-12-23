//! 以真實 PTY 執行 ommd。

use super::Sandbox;
use std::fs::File;
use std::io::{Read, Write};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::process::CommandExt;
use std::process::{Child, Command};
use std::time::{Duration, Instant};

const LIMIT: Duration = Duration::from_secs(60);
pub const UP: &[u8] = b"\x1b[A";
pub const DOWN: &[u8] = b"\x1b[B";
pub const ENTER: &[u8] = b"\r";
pub const ESC: &[u8] = b"\x1b";

pub struct Pty {
    master: File,
    child: Child,
    out: Vec<u8>,
}

impl Pty {
    pub fn start(sb: &Sandbox, args: &[&str]) -> Self {
        Self::sized(sb, args, 40, 200, b"")
    }

    /// 指定列數與欄數；`early` 在行程啟動之前就已送進終端機。
    pub fn sized(sb: &Sandbox, args: &[&str], rows: u16, cols: u16, early: &[u8]) -> Self {
        Self::spawn(sb.command(args), rows, cols, early)
    }

    /// 在 PTY 內執行任意命令。
    pub fn spawn(mut cmd: Command, rows: u16, cols: u16, early: &[u8]) -> Self {
        let (mut master, slave) = open_pty();
        resize(&master, rows, cols);
        master.write_all(early).unwrap();
        cmd.env("TERM", "xterm")
            .stdin(slave.try_clone().unwrap())
            .stdout(slave.try_clone().unwrap())
            .stderr(slave);
        // SAFETY: setsid／ioctl 皆為 async-signal-safe；讓 PTY 成為子行程的控制終端。
        unsafe {
            cmd.pre_exec(|| {
                if libc::setsid() < 0 || libc::ioctl(0, libc::TIOCSCTTY as _, 0) < 0 {
                    return Err(std::io::Error::last_os_error());
                }
                Ok(())
            });
        }
        let child = cmd.spawn().expect("spawn");
        Self { master, child, out: Vec::new() }
    }

    pub fn resize(&self, rows: u16, cols: u16) {
        resize(&self.master, rows, cols);
    }

    pub fn send(&mut self, bytes: &[u8]) {
        self.master.write_all(bytes).unwrap();
    }

    pub fn text(&mut self) -> String {
        let mut buf = [0u8; 4096];
        while let Ok(n) = self.master.read(&mut buf) {
            if n == 0 {
                break;
            }
            self.out.extend_from_slice(&buf[..n]);
        }
        String::from_utf8_lossy(&self.out).into_owned()
    }

    #[track_caller]
    pub fn wait_until(&mut self, what: &str, mut done: impl FnMut(&str) -> bool) {
        let deadline = Instant::now() + LIMIT;
        loop {
            let text = self.text();
            if done(&text) {
                return;
            }
            assert!(Instant::now() < deadline, "逾時：{what}：{text}");
            if let Some(status) = self.child.try_wait().unwrap() {
                let text = self.text();
                assert!(done(&text), "行程已結束（{status}），未等到「{what}」：{text}");
                return;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    #[track_caller]
    pub fn wait_text(&mut self, needle: &str) {
        self.wait_until(needle, |t| t.contains(needle));
    }

    /// 等對話框畫完（含最後一行按鍵說明）。
    #[track_caller]
    pub fn wait_dialog(&mut self, needle: &str) {
        self.wait_until(needle, |t| t.contains(needle) && t.contains("esc to cancel"));
    }

    /// 移到 Yes 並確認。
    pub fn choose_yes(&mut self) {
        self.send(DOWN);
        self.wait_text("❯ Yes, I trust this folder");
        self.send(ENTER);
    }

    #[track_caller]
    pub fn exit_code(&mut self) -> Option<i32> {
        let deadline = Instant::now() + LIMIT;
        loop {
            self.text();
            if let Some(status) = self.child.try_wait().unwrap() {
                self.text();
                return status.code();
            }
            assert!(Instant::now() < deadline, "逾時：行程結束：{}", self.text());
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    pub fn running(&mut self) -> bool {
        self.child.try_wait().unwrap().is_none()
    }
}

impl Drop for Pty {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn resize(master: &File, rows: u16, cols: u16) {
    let size = libc::winsize { ws_row: rows, ws_col: cols, ws_xpixel: 0, ws_ypixel: 0 };
    // SAFETY: 傳入有效的 fd 與 winsize。
    assert_eq!(unsafe { libc::ioctl(master.as_raw_fd(), libc::TIOCSWINSZ as _, &size) }, 0);
}

fn open_pty() -> (File, OwnedFd) {
    // SAFETY: 標準 POSIX PTY 開啟流程；fd 立即交由 File／OwnedFd 擁有。
    // O_CLOEXEC：並行測試的子行程不得繼承別人的 PTY。
    unsafe {
        let master = libc::posix_openpt(libc::O_RDWR | libc::O_NOCTTY | libc::O_CLOEXEC);
        assert!(master >= 0, "posix_openpt failed");
        let master = File::from_raw_fd(master);
        let fd = master.as_raw_fd();
        assert_eq!(libc::grantpt(fd), 0, "grantpt failed");
        assert_eq!(libc::unlockpt(fd), 0, "unlockpt failed");
        let mut name = [0 as libc::c_char; 128];
        assert_eq!(libc::ptsname_r(fd, name.as_mut_ptr(), name.len()), 0);
        let slave = libc::open(name.as_ptr(), libc::O_RDWR | libc::O_NOCTTY | libc::O_CLOEXEC);
        assert!(slave >= 0, "open pty slave failed");
        let flags = libc::fcntl(fd, libc::F_GETFL);
        libc::fcntl(fd, libc::F_SETFL, flags | libc::O_NONBLOCK);
        (master, OwnedFd::from_raw_fd(slave))
    }
}
