//! AC-292-17 與 statusLine：需要終端機的情境，以真實 PTY 驗證。

use crate::support::{model_json, Sandbox, ENDPOINT};
use std::fs::File;
use std::io::{Read, Write};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::process::CommandExt;
use std::process::Child;
use std::time::{Duration, Instant};

const LIMIT: Duration = Duration::from_secs(60);

struct Pty {
    master: File,
    child: Child,
    out: Vec<u8>,
}

impl Pty {
    fn start(sb: &Sandbox, args: &[&str]) -> Self {
        let (master, slave) = open_pty();
        let mut cmd = sb.command(args);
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
        let child = cmd.spawn().expect("spawn ommd");
        Self { master, child, out: Vec::new() }
    }

    fn text(&self) -> String {
        String::from_utf8_lossy(&self.out).into_owned()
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

    #[track_caller]
    fn wait_until(&mut self, what: &str, mut done: impl FnMut(&mut Self) -> bool) {
        let deadline = Instant::now() + LIMIT;
        loop {
            self.drain();
            if done(self) {
                return;
            }
            assert!(Instant::now() < deadline, "逾時：{what}：{}", self.text());
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    /// 等子行程結束並讀完輸出，回傳結束碼。
    fn exit_code(&mut self) -> Option<i32> {
        let mut code = None;
        self.wait_until("行程結束", |p| match p.child.try_wait().expect("try_wait") {
            Some(status) => {
                code = status.code();
                true
            }
            None => false,
        });
        self.drain();
        code
    }
}

impl Drop for Pty {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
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

/// 啟動 `ultrareview`、回答 y，回傳 (結束碼, 輸出)。
fn answer_yes(sb: &Sandbox) -> (Option<i32>, String) {
    let mut pty = Pty::start(sb, &["ultrareview"]);
    pty.wait_until("信任提示", |p| p.text().contains("Do you trust the files in"));
    pty.master.write_all(b"y\n").unwrap();
    let code = pty.exit_code();
    (code, pty.text())
}

#[test]
fn ac17_newline_in_folder_name_is_not_recorded() {
    let mut sb = Sandbox::new();
    let evil = format!("evil\n{}", sb.path("proj").display());
    std::fs::create_dir_all(sb.path(&evil)).unwrap();
    sb.cwd(&evil);
    sb.trust(&[&sb.path("other")]);
    let before = sb.trust_list();
    let (code, text) = answer_yes(&sb);
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("line break"), "{text}");
    assert_eq!(sb.trust_list(), before);
    assert_eq!(sb.hits(), 0, "{}", sb.requests());
}

#[test]
fn ultrareview_yes_records_the_folder_with_private_permissions() {
    let sb = Sandbox::new();
    let (_, text) = answer_yes(&sb);
    assert_eq!(sb.trust_list(), Some(format!("{}\n", sb.path("proj").display())), "{text}");
    let mode = |rel: &str| std::fs::metadata(sb.path(rel)).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode("home/.config/ommd"), 0o700);
    assert_eq!(mode("home/.config/ommd/trusted-folders"), 0o600);
}

/// 未信任時先詢問資料夾信任（D-114）；選 No 就結束，不顯示歡迎畫面、不送請求。
#[test]
fn interactive_start_is_blocked() {
    let sb = Sandbox::new();
    sb.store_key();
    sb.write("proj/ommd.json", &model_json(ENDPOINT, ""));
    let mut pty = Pty::start(&sb, &[]);
    pty.wait_until("信任對話框", |p| p.text().contains("esc to cancel"));
    pty.master.write_all(b"\r").unwrap();
    let code = pty.exit_code();
    let text = pty.text();
    assert_eq!((code, sb.hits()), (Some(1), 0), "{text}");
    assert!(text.contains("this folder isn't trusted"), "{text}");
    assert!(!text.contains("Type /help"), "{text}");
}

#[test]
fn status_line_command_does_not_inherit_the_variable() {
    let mut sb = Sandbox::new();
    sb.store_key();
    sb.env("OMMD_TRUST_WORKSPACE", "1");
    sb.env("D113_CONTROL", "present");
    let file = sb.path("statusline.env");
    let command = format!("env > '{0}.tmp' && mv '{0}.tmp' '{0}'", file.display());
    let settings = serde_json::json!({"statusLine": {"type": "command", "command": command}});
    sb.write("home/.ommd/settings.json", &settings.to_string());
    sb.write("proj/ommd.json", &model_json(ENDPOINT, ""));
    let mut pty = Pty::start(&sb, &["hi"]);
    pty.wait_until("statusLine 執行", |_| file.exists());
    let env = std::fs::read_to_string(&file).unwrap();
    assert!(env.contains("D113_CONTROL=present"), "對照組");
    assert!(!env.contains("OMMD_TRUST_WORKSPACE"));
}
