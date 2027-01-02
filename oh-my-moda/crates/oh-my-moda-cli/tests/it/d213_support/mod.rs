//! D-213 測試共用：127.0.0.1 模型 stub、隔離 HOME、PTY，以及把輸出還原成畫面的最小終端（不需要 tmux）。
#![allow(dead_code)]

#[path = "../common/pty.rs"]
mod pty;
pub mod screen;

use screen::Screen;
use serde_json::{json, Value};
use std::fs::File;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::fd::AsRawFd;
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Child, Command, Output, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// 單一等待條件的上限（到時即失敗）。
const STEP: Duration = Duration::from_secs(30);
/// 列數夠多，整份回覆都在畫面上。
const ROWS: u16 = 90;

pub fn text(t: &str) -> Value {
    json!([{"type": "text", "text": t}])
}

/// 依序回覆 `replies`，用完後回 `END`；回傳收到的請求與連接埠。
pub fn stub(replies: Vec<Value>) -> (Arc<Mutex<Vec<Value>>>, u16) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let bodies = Arc::new(Mutex::new(Vec::new()));
    let seen = bodies.clone();
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            serve(&mut stream, &replies, &seen);
        }
    });
    (bodies, port)
}

fn serve(stream: &mut TcpStream, replies: &[Value], bodies: &Mutex<Vec<Value>>) {
    let Some((head, body)) = read_request(stream) else { return };
    let (status, reply) = if head.starts_with("POST ") {
        let mut bodies = bodies.lock().unwrap();
        bodies.push(serde_json::from_str(&body).unwrap());
        let content = replies.get(bodies.len() - 1).cloned().unwrap_or_else(|| text("END"));
        let tool = content.as_array().unwrap().iter().any(|b| b["type"] == "tool_use");
        let reply = json!({"id": "msg", "type": "message", "role": "assistant", "model": "stub", "content": content,
                           "stop_reason": if tool { "tool_use" } else { "end_turn" },
                           "usage": {"input_tokens": 1, "output_tokens": 1}});
        ("200 OK", reply.to_string())
    } else {
        ("404 Not Found", "{}".to_string())
    };
    let _ = write!(
        stream,
        "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{reply}",
        reply.len()
    );
}

fn read_request(stream: &mut TcpStream) -> Option<(String, String)> {
    stream.set_read_timeout(Some(STEP)).ok()?;
    let (mut buf, mut tmp) = (Vec::new(), [0u8; 8192]);
    loop {
        let n = stream.read(&mut tmp).ok().filter(|n| *n > 0)?;
        buf.extend_from_slice(&tmp[..n]);
        let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") else { continue };
        let head = String::from_utf8_lossy(&buf[..pos]).into_owned();
        let len = head.lines().find_map(|l| l.to_ascii_lowercase().strip_prefix("content-length:")?.trim().parse().ok());
        if buf.len() >= pos + 4 + len.unwrap_or(0usize) {
            return Some((head, String::from_utf8_lossy(&buf[pos + 4..]).into_owned()));
        }
    }
}

pub struct Sandbox(tempfile::TempDir);

impl Sandbox {
    pub fn new() -> Self {
        let root = tempfile::Builder::new().prefix("ommd-d213-").tempdir().unwrap();
        for dir in ["home", "proj", "memory", "sessions", "tmp"] {
            std::fs::create_dir_all(root.path().join(dir)).unwrap();
        }
        std::fs::write(root.path().join("managed.json"), "{}").unwrap();
        Self(root)
    }

    pub fn path(&self, rel: &str) -> PathBuf {
        self.0.path().canonicalize().unwrap().join(rel)
    }

    fn cmd(&self, port: u16, envs: &[(&str, &str)], args: &[&str]) -> Command {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_ommd"));
        cmd.current_dir(self.path("proj"))
            .env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("HOME", self.path("home"))
            .env("OMMD_TMPDIR", self.path("tmp"))
            .env("OMMD_SESSIONS_DIR", self.path("sessions"))
            .env("OMMD_MEMORY_DIR", self.path("memory"))
            .env("OMMD_MANAGED_SETTINGS_FILE", self.path("managed.json"))
            .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
            .env("OMMD_AUTH_TOKEN", "test-fake-token")
            .env("OMMD_MODEL", "stub")
            .env("OMMD_TRUST_WORKSPACE", "1")
            .env("NO_PROXY", "127.0.0.1")
            .env("LC_ALL", "C.UTF-8")
            .env("TERM", "xterm-256color")
            .envs(envs.iter().copied())
            .args(args);
        cmd
    }

    /// stdin、stdout、stderr 都不是終端。
    pub fn piped(&self, port: u16, args: &[&str]) -> Output {
        self.cmd(port, &[], args).stdin(Stdio::null()).output().unwrap()
    }

    /// [`Self::piped`] 另帶環境變數與 stdin 內容。
    pub fn piped_with(&self, port: u16, envs: &[(&str, &str)], args: &[&str], stdin: &str) -> Output {
        let mut cmd = self.cmd(port, envs, args);
        cmd.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
        let mut child = cmd.spawn().unwrap();
        std::io::Write::write_all(&mut child.stdin.take().unwrap(), stdin.as_bytes()).unwrap();
        child.wait_with_output().unwrap()
    }

    /// 以權限模式 `mode` 啟動互動模式，等到輸入列出現。
    pub fn start(&self, port: u16, cols: u16, envs: &[(&str, &str)], mode: &str) -> Tui {
        self.start_with(port, cols, envs, &["--permission-mode", mode])
    }

    /// 以參數 `args` 啟動互動模式，等到輸入列出現。
    pub fn start_with(&self, port: u16, cols: u16, envs: &[(&str, &str)], args: &[&str]) -> Tui {
        let tui = Tui::spawn(self.cmd(port, envs, &[&["--interactive"], args].concat()), cols);
        tui.wait_for("❯");
        tui
    }

    /// 互動模式送出 `go`，等到畫面出現 `end`。
    pub fn ask(&self, port: u16, cols: u16, envs: &[(&str, &str)], end: &str) -> Tui {
        let mut tui = self.start(port, cols, envs, "bypassPermissions");
        tui.send("go\r");
        tui.wait_for(end);
        tui
    }

    /// 互動模式送出 `go`，等到 `end` 並再等回合結束列（` · done `），
    /// 才回傳畫面，避免擷取到還在進行中的底部列。
    pub fn ask_done(&self, port: u16, cols: u16, envs: &[(&str, &str)], end: &str) -> Tui {
        let mut tui = self.ask(port, cols, envs, end);
        tui.wait_for(" · done ");
        tui
    }
}

/// 在 PTY 上執行的 ommd。
pub struct Tui {
    child: Child,
    master: File,
    out: Arc<Mutex<Vec<u8>>>,
    cols: u16,
}

impl Tui {
    fn spawn(mut cmd: Command, cols: u16) -> Self {
        let (master, slave) = pty::open(Some((cols, ROWS)));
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
        Self { child: cmd.spawn().unwrap(), master, out, cols }
    }

    pub fn raw(&self) -> String {
        String::from_utf8_lossy(&self.out.lock().unwrap()).into_owned()
    }

    pub fn screen(&self) -> Screen {
        Screen::replay(&self.raw(), self.cols as usize, ROWS as usize)
    }

    /// 改變終端大小；之後的 [`Self::screen`] 以新寬度重播，因此只能看縮放後才印出的列。
    pub fn resize(&mut self, cols: u16) {
        let size = libc::winsize { ws_row: ROWS, ws_col: cols, ws_xpixel: 0, ws_ypixel: 0 };
        // SAFETY: master 是有效的 pty fd，size 在呼叫期間有效。
        assert_eq!(unsafe { libc::ioctl(self.master.as_raw_fd(), libc::TIOCSWINSZ as _, &size) }, 0);
        self.cols = cols;
    }

    pub fn wait_for(&self, needle: &str) {
        let start = Instant::now();
        while !self.screen().rows().iter().any(|r| r.contains(needle)) {
            assert!(start.elapsed() < STEP, "等不到 {needle:?}；畫面：\n{}", self.screen().rows().join("\n"));
            std::thread::sleep(Duration::from_millis(30));
        }
    }

    pub fn send(&mut self, keys: &str) {
        self.master.write_all(keys.as_bytes()).unwrap();
    }
}

impl Drop for Tui {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
