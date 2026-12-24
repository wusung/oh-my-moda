//! D-244、D-245 共用：隔離 HOME、假金鑰、記錄連線的本機 stub，以及外洩檢查。
//!
//! 子行程一律 `env_clear()`，不繼承執行者的代理與金鑰變數。
#![allow(dead_code)] // 每個測試檔只用到其中一部分

#[path = "../common/pty.rs"]
mod pty;

use std::fs::File;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const LIMIT: Duration = Duration::from_secs(60);
pub const REPLY: &str = "stub-reply-text";
/// 代理網址中的假帳號密碼，以及它們的 `Basic` 編碼。
const SECRETS: [&str; 3] = ["fakeuser", "fakepass", "ZmFrZXVzZXI6ZmFrZXBhc3M"];

/// 讀一個請求，回傳標頭（含請求行）；TLS 或中斷的連線回 `None`。
pub fn read_head(stream: &mut impl Read) -> Option<String> {
    let (mut buf, mut tmp) = (Vec::new(), [0u8; 8192]);
    loop {
        let n = stream.read(&mut tmp).ok().filter(|n| *n > 0)?;
        buf.extend_from_slice(&tmp[..n]);
        let Some(end) = buf.windows(4).position(|w| w == b"\r\n\r\n") else { continue };
        let head = String::from_utf8_lossy(&buf[..end]).into_owned();
        let length = head.lines().find_map(|l| l.to_ascii_lowercase().strip_prefix("content-length:")?.trim().parse().ok());
        if buf.len() >= end + 4 + length.unwrap_or(0usize) {
            return Some(head);
        }
    }
}

/// 端點與代理共用的 stub：模型請求回 [`REPLY`]，`CONNECT` 一律拒絕。
pub struct Stub {
    pub port: u16,
    seen: Arc<Mutex<Vec<String>>>,
}

impl Stub {
    pub fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let seen: Arc<Mutex<Vec<String>>> = Arc::default();
        let log = Arc::clone(&seen);
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let log = Arc::clone(&log);
                std::thread::spawn(move || serve(stream, &log));
            }
        });
        Self { port, seen }
    }

    pub fn url(&self) -> String {
        format!("http://127.0.0.1:{}", self.port)
    }

    /// 每條連線一筆；不是 HTTP（例如 TLS）的連線為空字串，因此數量為 0 表示完全沒有連線。
    pub fn seen(&self) -> Vec<String> {
        self.seen.lock().unwrap().clone()
    }
}

fn serve(mut stream: TcpStream, log: &Mutex<Vec<String>>) {
    let index = {
        let mut log = log.lock().unwrap();
        log.push(String::new());
        log.len() - 1
    };
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let Some(head) = read_head(&mut stream) else { return };
    let line = head.lines().next().unwrap_or_default().to_string();
    log.lock().unwrap()[index] = head;
    let (status, body) = if line.starts_with("CONNECT") {
        ("403 Forbidden", String::new())
    } else if line.starts_with("POST") {
        let content = serde_json::json!([{"type": "text", "text": REPLY}]);
        let usage = serde_json::json!({"input_tokens": 1, "output_tokens": 1});
        let reply = serde_json::json!({"id": "m", "type": "message", "role": "assistant", "model": "stub",
            "content": content, "stop_reason": "end_turn", "usage": usage});
        ("200 OK", reply.to_string())
    } else {
        ("200 OK", r#"{"data":[{"id":"stub"}]}"#.to_string())
    };
    let _ = write!(
        stream,
        "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
        body.len()
    );
}

pub struct Output {
    pub code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
}

pub struct Sandbox {
    dir: tempfile::TempDir,
    envs: Vec<(String, String)>,
    inputs: Mutex<Vec<PathBuf>>,
}

impl Sandbox {
    pub fn new(endpoint: &str) -> Self {
        let dir = tempfile::Builder::new().prefix("ommd-d245-").tempdir().unwrap();
        for d in ["home/.ommd", "home/.claude", "proj/.claude", "tmp"] {
            std::fs::create_dir_all(dir.path().join(d)).unwrap();
        }
        std::fs::write(dir.path().join("managed.json"), "{}").unwrap();
        let sandbox = Self { dir, envs: Vec::new(), inputs: Mutex::default() };
        sandbox.with("OMMD_BASE_URL", endpoint).with("OMMD_TRUST_WORKSPACE", "1")
    }

    pub fn with(mut self, name: &str, value: &str) -> Self {
        self = self.without(name);
        self.envs.push((name.into(), value.into()));
        self
    }

    pub fn without(mut self, name: &str) -> Self {
        self.envs.retain(|(n, _)| n != name);
        self
    }

    pub fn path(&self, rel: &str) -> PathBuf {
        self.dir.path().join(rel)
    }

    /// 寫入測試的輸入檔；外洩檢查略過這些檔。
    pub fn write(&self, rel: &str, content: impl ToString) -> PathBuf {
        let path = self.path(rel);
        std::fs::write(&path, content.to_string()).unwrap();
        self.inputs.lock().unwrap().push(path.clone());
        path
    }

    pub fn command(&self, args: &[&str]) -> Command {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_ommd"));
        cmd.env_clear()
            .current_dir(self.path("proj"))
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("HOME", self.path("home"))
            .env("OMMD_TMPDIR", self.path("tmp"))
            .env("TMPDIR", self.path("tmp"))
            .env("OMMD_MANAGED_SETTINGS_FILE", self.path("managed.json"))
            .env("OMMD_AUTH_TOKEN", "test-fake-token")
            .env("OMMD_MODEL", "stub")
            .env("CLAUDE_CODE_MAX_RETRIES", "1")
            .env("TERM", "xterm-256color")
            .env("LC_ALL", "C.UTF-8")
            .envs(self.envs.iter().map(|(k, v)| (k, v)))
            .args(["--debug-file"])
            .arg(self.path("debug.log"))
            .args(args);
        cmd
    }

    /// 執行到結束，並確認輸出與寫出的檔案都沒有代理的帳號密碼。
    #[track_caller]
    pub fn run(&self, args: &[&str]) -> Output {
        self.run_command(self.command(args))
    }

    #[track_caller]
    pub fn run_command(&self, cmd: Command) -> Output {
        let out = assert_cmd::Command::from_std(cmd).write_stdin("").timeout(LIMIT).output().expect("run ommd");
        let text = |b: &[u8]| String::from_utf8_lossy(b).into_owned();
        let out = Output { code: out.status.code(), stdout: text(&out.stdout), stderr: text(&out.stderr) };
        assert_clean("stdout", &out.stdout);
        assert_clean("stderr", &out.stderr);
        self.assert_files_clean();
        out
    }

    #[track_caller]
    pub fn assert_files_clean(&self) {
        let inputs = self.inputs.lock().unwrap().clone();
        let mut dirs = vec![self.dir.path().to_path_buf()];
        while let Some(dir) = dirs.pop() {
            for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
                let path = entry.path();
                if entry.file_type().is_ok_and(|t| t.is_dir()) {
                    dirs.push(path);
                } else if !inputs.contains(&path) {
                    let content = std::fs::read(&path).unwrap_or_default();
                    assert_clean(&path.display().to_string(), &String::from_utf8_lossy(&content));
                }
            }
        }
    }
}

#[track_caller]
fn assert_clean(what: &str, text: &str) {
    for secret in SECRETS {
        assert!(!text.contains(secret), "{what} 含代理的帳號密碼：{text}");
    }
}

/// PTY 上的互動會話。
pub struct Session {
    child: pty::PtyChild,
    master: File,
    out: Vec<u8>,
}

impl Session {
    pub fn start(sandbox: &Sandbox) -> Self {
        let (master, slave) = pty::open(Some((200, 40)));
        pty::set_nonblocking(&master);
        let cmd = sandbox.command(&["--prompt-suggestions", "false"]);
        Self { child: pty::spawn(cmd, &slave), master, out: Vec::new() }
    }

    fn text(&mut self) -> String {
        let mut buf = [0u8; 4096];
        while let Ok(n @ 1..) = self.master.read(&mut buf) {
            self.out.extend_from_slice(&buf[..n]);
        }
        String::from_utf8_lossy(&self.out).into_owned()
    }

    #[track_caller]
    fn wait<T>(&mut self, what: &str, mut done: impl FnMut(&mut Self, &str) -> Option<T>) -> T {
        let deadline = Instant::now() + LIMIT;
        loop {
            let text = self.text();
            if let Some(found) = done(self, &text) {
                return found;
            }
            assert!(Instant::now() < deadline, "等不到 {what}；畫面：\n{text}");
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    #[track_caller]
    pub fn wait_prompt(&mut self) {
        self.wait("提示字元", |_, text| text.contains("❯ ").then_some(()));
    }

    /// 送出一行，等 `needle` 在送出之後出現。
    #[track_caller]
    pub fn send(&mut self, line: &str, needle: &str) {
        let from = self.text().len();
        self.master.write_all(format!("{line}\r").as_bytes()).unwrap();
        self.wait(needle, |_, text| text.get(from..)?.contains(needle).then_some(()));
    }

    /// 等行程自己結束；回傳結束碼與整個畫面。
    #[track_caller]
    pub fn finish(&mut self) -> (Option<i32>, String) {
        let code = self.wait("行程結束", |s, _| s.child.try_wait().unwrap().map(|status| status.code()));
        (code, self.screen())
    }

    /// 目前的畫面；同時確認沒有代理的帳號密碼。
    #[track_caller]
    pub fn screen(&mut self) -> String {
        let text = self.text();
        assert_clean("畫面", &text);
        text
    }
}
