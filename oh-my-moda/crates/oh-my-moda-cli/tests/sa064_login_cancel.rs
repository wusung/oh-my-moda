//! SA-064（AC-064-05）：TTY 下 `ommd auth login` 讀取金鑰時的取消路徑，以真實 PTY 驗證。
//!
//! PTY 是子行程的控制終端，送 `\x03` 由行規轉成 SIGINT（與使用者按 Ctrl-C 相同）。
//! 每個案例都檢查：結束碼、訊息、終端回顯（tcgetattr）、憑證檔。
//! HOME 隔離、金鑰為假值；端點指向本機 stub，並斷言登入不送任何請求。
//! 逾時路徑以參數注入秒數，見 `src/commands/auth/login/secret_input/tests.rs`。
#![cfg(unix)]

use std::fs::File;
use std::io::{ErrorKind, Read, Write};
use std::net::TcpListener;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Child, Command, ExitStatus};
use std::time::{Duration, Instant};
use tempfile::TempDir;

const FAKE_KEY: &str = "sk-fake-sa064-0123456789";
const PROMPT_END: &str = "Ctrl-C 取消）：";
const CANCELLED: &str = "登入取消（Ctrl-C），未儲存任何憑證";
/// 等待啟動與提示出現的上限（全機編譯時啟動可能較慢）。
const STARTUP: Duration = Duration::from_secs(30);
/// 送出按鍵後必須結束的上限（驗收條件 1）。
const EXIT_LIMIT: Duration = Duration::from_secs(2);

struct LoginPty {
    master: File,
    /// 父行程保留 slave，子行程結束後仍可檢查 termios。
    slave: OwnedFd,
    child: Child,
    home: TempDir,
    stub: TcpListener,
    out: Vec<u8>,
}

impl LoginPty {
    /// 啟動 `ommd auth login --provider moda`，等到金鑰提示出現。
    fn start() -> Self {
        let home = tempfile::Builder::new()
            .prefix("ommd-sa064-")
            .tempdir()
            .expect("create isolated HOME");
        let stub = TcpListener::bind("127.0.0.1:0").expect("bind stub");
        stub.set_nonblocking(true).expect("nonblocking stub");
        let port = stub.local_addr().expect("stub addr").port();

        let (master, slave) = open_pty();
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_ommd"));
        cmd.args(["auth", "login", "--provider", "moda"])
            .env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("HOME", home.path())
            .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
            .current_dir(home.path())
            .stdin(slave.try_clone().expect("dup slave"))
            .stdout(slave.try_clone().expect("dup slave"))
            .stderr(slave.try_clone().expect("dup slave"));
        // SAFETY: setsid／ioctl 皆為 async-signal-safe；讓 PTY 成為子行程的控制終端。
        unsafe {
            cmd.pre_exec(|| {
                if libc::setsid() < 0 || libc::ioctl(0, libc::TIOCSCTTY as _, 0) < 0 {
                    return Err(std::io::Error::last_os_error());
                }
                Ok(())
            });
        }
        let child = cmd.spawn().expect("spawn ommd auth login");
        let mut pty = LoginPty {
            master,
            slave,
            child,
            home,
            stub,
            out: Vec::new(),
        };
        let deadline = Instant::now() + STARTUP;
        while !pty.text().contains(PROMPT_END) {
            assert!(Instant::now() < deadline, "提示未出現：{}", pty.text());
            pty.drain();
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(!pty.echo_on(), "提示出現時回顯應已關閉");
        pty
    }

    fn send(&mut self, bytes: &[u8]) {
        self.master.write_all(bytes).expect("write to pty");
    }

    fn drain(&mut self) {
        let mut buf = [0u8; 4096];
        while let Ok(n) = self.master.read(&mut buf) {
            if n == 0 {
                break;
            }
            self.out.extend_from_slice(&buf[..n]);
        }
    }

    fn text(&self) -> String {
        String::from_utf8_lossy(&self.out).into_owned()
    }

    fn echo_on(&self) -> bool {
        // SAFETY: termios 以零初始化後由 tcgetattr 填入；slave 在 self 存活期間有效。
        unsafe {
            let mut t: libc::termios = std::mem::zeroed();
            assert_eq!(libc::tcgetattr(self.slave.as_raw_fd(), &mut t), 0);
            t.c_lflag & libc::ECHO != 0
        }
    }

    /// 等子行程在期限內自行結束；逾時即失敗（由 Drop 強制結束）。
    fn wait_exit(&mut self, limit: Duration) -> ExitStatus {
        let deadline = Instant::now() + limit;
        loop {
            self.drain();
            if let Some(status) = self.child.try_wait().expect("try_wait") {
                self.drain();
                return status;
            }
            assert!(
                Instant::now() < deadline,
                "{limit:?} 內沒有結束（回顯開啟＝{}）：{}",
                self.echo_on(),
                self.text()
            );
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    fn credential_file(&self) -> PathBuf {
        self.home.path().join(".ommd/.credentials.json")
    }

    fn assert_no_request(&self) {
        let err = self.stub.accept().expect_err("登入不應送出任何請求");
        assert_eq!(err.kind(), ErrorKind::WouldBlock);
    }

    fn assert_cancelled_by_ctrl_c(&mut self) {
        let status = self.wait_exit(EXIT_LIMIT);
        let text = self.text();
        assert_eq!(status.code(), Some(130), "{status:?}：{text}");
        assert!(text.contains(CANCELLED), "缺少取消訊息：{text}");
        assert!(!text.contains("已登入"), "取消後不得登入：{text}");
        assert!(self.echo_on(), "取消後回顯未還原");
        assert!(!self.credential_file().exists(), "取消後不得有憑證檔");
        self.assert_no_request();
    }
}

impl Drop for LoginPty {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn open_pty() -> (File, OwnedFd) {
    // SAFETY: 標準 POSIX PTY 開啟流程；fd 立即交由 File／OwnedFd 擁有。
    // O_CLOEXEC：並行測試的子行程不得繼承別人的 PTY。
    unsafe {
        let master = libc::posix_openpt(libc::O_RDWR | libc::O_NOCTTY);
        assert!(master >= 0, "posix_openpt failed");
        libc::fcntl(master, libc::F_SETFD, libc::FD_CLOEXEC);
        let master = File::from_raw_fd(master);
        let fd = master.as_raw_fd();
        assert_eq!(libc::grantpt(fd), 0, "grantpt failed");
        assert_eq!(libc::unlockpt(fd), 0, "unlockpt failed");
        let mut name = [0 as libc::c_char; 128];
        assert_eq!(libc::ptsname_r(fd, name.as_mut_ptr(), name.len()), 0);
        let slave = libc::open(
            name.as_ptr(),
            libc::O_RDWR | libc::O_NOCTTY | libc::O_CLOEXEC,
        );
        assert!(slave >= 0, "open pty slave failed");
        let flags = libc::fcntl(fd, libc::F_GETFL);
        libc::fcntl(fd, libc::F_SETFL, flags | libc::O_NONBLOCK);
        (master, OwnedFd::from_raw_fd(slave))
    }
}

#[test]
fn ctrl_c_once_cancels() {
    let mut pty = LoginPty::start();
    pty.send(b"\x03");
    pty.assert_cancelled_by_ctrl_c();
}

#[test]
fn ctrl_c_after_partial_key_cancels() {
    let mut pty = LoginPty::start();
    pty.send(&FAKE_KEY.as_bytes()[..10]);
    std::thread::sleep(Duration::from_millis(200));
    pty.send(b"\x03");
    pty.assert_cancelled_by_ctrl_c();
    assert!(!pty.text().contains(&FAKE_KEY[..10]), "金鑰片段不得出現在畫面");
}

#[test]
fn key_and_enter_right_after_ctrl_c_is_not_saved() {
    let mut pty = LoginPty::start();
    pty.send(format!("\x03{FAKE_KEY}\n").as_bytes());
    pty.assert_cancelled_by_ctrl_c();
}

#[test]
fn normal_key_logs_in_without_echo() {
    let mut pty = LoginPty::start();
    pty.send(format!("{FAKE_KEY}\n").as_bytes());
    let status = pty.wait_exit(STARTUP);
    let text = pty.text();
    assert_eq!(status.code(), Some(0), "{text}");
    assert!(text.contains("已登入提供者 'moda'"), "{text}");
    assert!(!text.contains(FAKE_KEY), "金鑰不得出現在畫面");
    assert!(pty.echo_on(), "登入後回顯未還原");
    let saved = std::fs::read_to_string(pty.credential_file()).expect("credential file");
    assert!(saved.contains(FAKE_KEY), "憑證檔應含輸入的金鑰");
    pty.assert_no_request();
}

#[test]
fn blank_enter_cancels() {
    for input in ["\n", "   \n"] {
        let mut pty = LoginPty::start();
        pty.send(input.as_bytes());
        let status = pty.wait_exit(EXIT_LIMIT);
        let text = pty.text();
        assert_eq!(status.code(), Some(1), "輸入 {input:?}：{text}");
        assert!(text.contains("登入取消：未輸入 API 金鑰"), "{text}");
        assert!(pty.echo_on(), "取消後回顯未還原");
        assert!(!pty.credential_file().exists());
    }
}
