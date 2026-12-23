//! D-217／D-218 測試用：在 PTY 上執行真正的 ommd，模型是 127.0.0.1 stub，金鑰是假的，
//! HOME、cwd、暫存目錄都是測試自己的目錄。不依賴 tmux。
#![allow(dead_code)]

pub mod screen;
pub mod stub;

use std::fs::File;
use std::io::{Read, Write};
use std::os::fd::{AsRawFd, FromRawFd};
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// 單一等待條件的上限（到時即失敗，不作為同步手段）。
pub const STEP: Duration = Duration::from_secs(30);
pub const ASK: &str = "Allow this action? [y/n]: ";
pub const ESC: &str = "\x1b";
pub const CTRL_C: &str = "\x03";
pub const NOTE: &str = "[Request interrupted by user]";
pub const TOOL_NOTE: &str = "[Request interrupted by user for tool use]";

/// 終端大小（欄, 列）；`None` 為大小未知，ommd 改用逐行輸出。
pub type Size = Option<(u16, u16)>;
pub const BAR: Size = Some((120, 40));

pub struct Sandbox(tempfile::TempDir);

impl Sandbox {
    pub fn new() -> Self {
        let root = tempfile::Builder::new().prefix("ommd-d217-").tempdir().unwrap();
        for dir in ["home/.ommd", "proj", "memory", "tmp"] {
            std::fs::create_dir_all(root.path().join(dir)).unwrap();
        }
        std::fs::write(root.path().join("managed.json"), "{}").unwrap();
        Self(root)
    }

    pub fn path(&self, rel: &str) -> PathBuf {
        self.0.path().canonicalize().unwrap().join(rel)
    }

    /// 專案目錄內是否有這個標記檔。
    pub fn ran(&self, marker: &str) -> bool {
        self.path("proj").join(marker).exists()
    }

    pub fn settings(&self, settings: serde_json::Value) {
        std::fs::write(self.path("home/.ommd/settings.json"), settings.to_string()).unwrap();
    }

    pub fn command(&self, port: u16, args: &[&str]) -> Command {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_ommd"));
        cmd.current_dir(self.path("proj"))
            .env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("HOME", self.path("home"))
            .env("OMMD_SESSIONS_DIR", self.path("sessions"))
            .env("OMMD_MEMORY_DIR", self.path("memory"))
            .env("OMMD_INTERRUPT_DIR", self.path("interrupts"))
            .env("OMMD_TMPDIR", self.path("tmp"))
            .env("OMMD_MANAGED_SETTINGS_FILE", self.path("managed.json"))
            .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
            .env("OMMD_AUTH_TOKEN", "test-fake-token")
            .env("OMMD_MODEL", "stub")
            .env("OMMD_TRUST_WORKSPACE", "1")
            .env("NO_PROXY", "127.0.0.1")
            .env("TERM", "xterm-256color")
            .env("LC_ALL", "C.UTF-8")
            .args(args);
        cmd
    }

    /// 以 `-p` 執行到結束，回傳是否成功。
    pub fn print(&self, port: u16, args: &[&str], envs: &[(&str, &str)]) -> bool {
        let mut cmd = self.command(port, args);
        cmd.envs(envs.iter().copied()).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        let mut child = cmd.spawn().unwrap();
        let start = Instant::now();
        loop {
            if let Some(status) = child.try_wait().unwrap() {
                return status.success();
            }
            if start.elapsed() > STEP {
                let _ = child.kill();
                let _ = child.wait();
                panic!("ommd -p 沒有結束");
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    /// 唯一一個會話的對話檔。
    pub fn transcript(&self) -> PathBuf {
        let files: Vec<PathBuf> = std::fs::read_dir(self.path("sessions"))
            .unwrap()
            .map(|e| e.unwrap().path())
            .filter(|p| p.to_string_lossy().ends_with(".messages.jsonl"))
            .collect();
        assert_eq!(files.len(), 1, "{files:?}");
        files[0].clone()
    }
}

/// 終端設定中會影響使用者的部分。
#[derive(Debug, PartialEq, Eq)]
pub struct Modes(libc::tcflag_t, libc::tcflag_t, libc::tcflag_t, Vec<libc::cc_t>);

/// 在 PTY 上執行的互動 ommd。
pub struct Tui {
    pub child: Child,
    master: File,
    slave: File,
    size: Size,
    out: Arc<Mutex<Vec<u8>>>,
}

impl Tui {
    pub fn spawn(mut cmd: Command, size: Size) -> Self {
        let (mut master, mut slave) = (0, 0);
        let winsize = size.map(|(ws_col, ws_row)| libc::winsize { ws_row, ws_col, ws_xpixel: 0, ws_ypixel: 0 });
        // SAFETY: openpty 寫入兩個有效 fd，之後各由一個 File 擁有。
        let (master, slave) = unsafe {
            let null = std::ptr::null_mut::<libc::c_void>();
            let size = winsize.as_ref().map_or(std::ptr::null(), |w| w as *const _);
            assert_eq!(libc::openpty(&mut master, &mut slave, null.cast(), null.cast(), size), 0);
            libc::fcntl(master, libc::F_SETFD, libc::FD_CLOEXEC);
            libc::fcntl(slave, libc::F_SETFD, libc::FD_CLOEXEC);
            // 一般終端已開啟 IUTF8；ommd 啟動時也會開（D-020），先開好才能比較前後設定。
            let mut t: libc::termios = std::mem::zeroed();
            assert_eq!(libc::tcgetattr(slave, &mut t), 0);
            t.c_iflag |= libc::IUTF8;
            assert_eq!(libc::tcsetattr(slave, libc::TCSANOW, &t), 0);
            (File::from_raw_fd(master), File::from_raw_fd(slave))
        };
        let out = Arc::new(Mutex::new(Vec::new()));
        let (mut reader, sink) = (master.try_clone().unwrap(), out.clone());
        std::thread::spawn(move || {
            let mut buf = [0u8; 4096];
            while let Ok(n @ 1..) = reader.read(&mut buf) {
                sink.lock().unwrap().extend_from_slice(&buf[..n]);
            }
        });
        let io = || Stdio::from(slave.try_clone().unwrap());
        cmd.stdin(io()).stdout(io()).stderr(io());
        // SAFETY: setsid／ioctl 皆為 async-signal-safe；fd 0 已是 pty slave。
        unsafe {
            cmd.pre_exec(|| {
                if libc::setsid() < 0 || libc::ioctl(0, libc::TIOCSCTTY as _, 0) < 0 {
                    return Err(std::io::Error::last_os_error());
                }
                Ok(())
            });
        }
        Self { child: cmd.spawn().unwrap(), master, slave, size, out }
    }

    /// 啟動互動模式並等到輸入列出現。
    pub fn start(sb: &Sandbox, port: u16, size: Size, args: &[&str]) -> Self {
        let tui = Self::spawn(sb.command(port, &[&["--interactive"], args].concat()), size);
        tui.wait_count("❯ ", 1);
        tui
    }

    /// 終端收到的全部輸出。
    pub fn raw(&self) -> String {
        String::from_utf8_lossy(&self.out.lock().unwrap()).into_owned()
    }

    /// 目前畫面上看得到的文字。
    pub fn screen(&self) -> String {
        screen::render(&self.out.lock().unwrap(), self.size.unwrap_or((120, 200)))
    }

    pub fn count(&self, needle: &str) -> usize {
        self.raw().matches(needle).count()
    }

    pub fn wait_count(&self, needle: &str, n: usize) {
        self.wait(&format!("{needle:?} 第 {n} 次"), || self.count(needle) >= n);
    }

    pub fn wait(&self, what: &str, ok: impl Fn() -> bool) {
        let start = Instant::now();
        while !ok() {
            assert!(start.elapsed() < STEP, "等不到{what}；畫面：\n{}", self.screen());
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    pub fn send(&mut self, keys: &str) {
        self.master.write_all(keys.as_bytes()).unwrap();
    }

    /// 第 `n` 次中斷訊息出現。
    pub fn wait_interrupted(&self, n: usize) {
        self.wait_count("Interrupted · ", n);
    }

    /// 終端設定（開啟從端只為讀取）。
    pub fn modes(&self) -> Modes {
        // SAFETY: tcgetattr 只寫入 termios。
        let t = unsafe {
            let mut t: libc::termios = std::mem::zeroed();
            assert_eq!(libc::tcgetattr(self.slave.as_raw_fd(), &mut t), 0);
            t
        };
        Modes(t.c_iflag, t.c_oflag, t.c_lflag, t.c_cc.to_vec())
    }

    /// 等 ommd 自己結束。
    pub fn wait_exit(&mut self) {
        let start = Instant::now();
        while self.child.try_wait().unwrap().is_none() {
            assert!(start.elapsed() < STEP, "ommd 沒有結束；畫面：\n{}", self.screen());
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}

impl Drop for Tui {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
