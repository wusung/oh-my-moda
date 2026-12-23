//! D-184 測試用：在 PTY（120x40）上執行真正的 ommd。模型是 127.0.0.1 stub，MCP server 是
//! `fixtures/sa305_mcp_server.py`，HOME、cwd 都是暫存目錄，金鑰是假的。

use serde_json::{json, Value};
use std::fs::File;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::fd::FromRawFd;
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

/// 單一等待條件的上限（到時即失敗，不作為同步手段）。
const STEP: Duration = Duration::from_secs(30);
pub const COLS: usize = 120;
pub const ROWS: usize = 40;
pub const START: &str = "\r\nPermission required for: ";
pub const ASK: &str = "\r\nAllow this action? [y/n]: ";
const CLASSIFIER_MARK: &str = "You are a permission classifier";
const MCP_SERVER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/sa305_mcp_server.py");

/// 模型 stub；`GET /fetch…` 供 webfetch 使用。
#[derive(Default)]
pub struct Stub {
    bodies: Mutex<Vec<Value>>,
    gets: Mutex<Vec<String>>,
    changed: Condvar,
}

impl Stub {
    /// 依序回覆 `replies`，用完後一律回文字 `END`；分類器請求一律回無法判定的文字。
    fn serve_on(listener: TcpListener, replies: Vec<Value>) -> Arc<Self> {
        let stub = Arc::new(Stub::default());
        let (shared, replies) = (stub.clone(), Arc::new(replies));
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let (shared, replies) = (shared.clone(), replies.clone());
                std::thread::spawn(move || shared.answer(stream, &replies));
            }
        });
        stub
    }

    fn answer(&self, mut stream: TcpStream, replies: &[Value]) {
        let Some((head, body)) = read_request(&mut stream) else { return };
        if !head.starts_with("POST ") {
            let target = head.split(' ').nth(1).unwrap_or_default().to_string();
            let found = target.starts_with("/fetch");
            if found {
                self.gets.lock().unwrap().push(target);
            }
            let status = if found { "200 OK" } else { "404 Not Found" };
            let _ = write!(stream, "HTTP/1.1 {status}\r\ncontent-length: 2\r\nconnection: close\r\n\r\n{{}}");
            return;
        }
        let content = if body.contains(CLASSIFIER_MARK) {
            json!({"type": "text", "text": "I am not sure"})
        } else {
            let mut bodies = self.bodies.lock().unwrap();
            bodies.push(serde_json::from_str(&body).unwrap());
            self.changed.notify_all();
            replies.get(bodies.len() - 1).cloned().unwrap_or_else(|| json!({"type": "text", "text": "END"}))
        };
        let stop = if content["type"] == "tool_use" { "tool_use" } else { "end_turn" };
        let reply = json!({"id": "msg", "type": "message", "role": "assistant", "model": "stub", "content": [content],
                           "stop_reason": stop, "usage": {"input_tokens": 1, "output_tokens": 1}})
        .to_string();
        let _ = write!(
            stream,
            "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{reply}",
            reply.len()
        );
    }

    /// 等到收到第 `n` 個主對話請求，回傳其 JSON。
    pub fn request(&self, n: usize) -> Value {
        let bodies = self.bodies.lock().unwrap();
        let (bodies, wait) = self.changed.wait_timeout_while(bodies, STEP, |b| b.len() < n).unwrap();
        assert!(!wait.timed_out(), "等不到第 {n} 個請求");
        bodies[n - 1].clone()
    }

    /// webfetch 送出的請求目標（路徑與查詢字串）。
    pub fn fetched(&self) -> Vec<String> {
        self.gets.lock().unwrap().clone()
    }
}

fn read_request(stream: &mut TcpStream) -> Option<(String, String)> {
    stream.set_read_timeout(Some(STEP)).ok()?;
    let (mut buf, mut tmp) = (Vec::new(), [0u8; 65536]);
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

/// 隔離的 HOME 與專案；MCP server 名為 `srv`，工具為 `send`。
pub struct Sandbox {
    root: tempfile::TempDir,
    listener: TcpListener,
}

impl Sandbox {
    pub fn new() -> Self {
        Self::with_about("Send a message")
    }

    /// `about` 是 MCP 工具的說明。
    pub fn with_about(about: &str) -> Self {
        let root = tempfile::Builder::new().prefix("ommd-d184-").tempdir().unwrap();
        for dir in ["home", "proj", "memory", "tmp"] {
            std::fs::create_dir_all(root.path().join(dir)).unwrap();
        }
        std::fs::write(root.path().join("managed.json"), "{}").unwrap();
        let sb = Self { root, listener: TcpListener::bind("127.0.0.1:0").unwrap() };
        let env = json!({"STUB_LOG": sb.path("mcp.log"), "STUB_PAGES": r#"[["send"]]"#, "STUB_ABOUT": about});
        let server = json!({"command": "python3", "args": ["-I", MCP_SERVER], "env": env});
        std::fs::write(sb.path("mcp.json"), json!({"mcpServers": {"srv": server}}).to_string()).unwrap();
        sb
    }

    pub fn path(&self, rel: &str) -> PathBuf {
        self.root.path().canonicalize().unwrap().join(rel)
    }

    /// 模型 stub 的埠號。
    pub fn port(&self) -> u16 {
        self.listener.local_addr().unwrap().port()
    }

    /// 在隔離環境執行 `program`。
    pub fn command(&self, program: &str) -> Command {
        let mut cmd = Command::new(program);
        cmd.current_dir(self.path("proj"))
            .env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("HOME", self.path("home"))
            .env("OMMD_SESSIONS_DIR", self.path("sessions"))
            .env("OMMD_MEMORY_DIR", self.path("memory"))
            .env("OMMD_TMPDIR", self.path("tmp"))
            .env("OMMD_MANAGED_SETTINGS_FILE", self.path("managed.json"))
            .env("OMMD_BASE_URL", format!("http://127.0.0.1:{}", self.port()))
            .env("OMMD_AUTH_TOKEN", "test-fake-token")
            .env("OMMD_TRUST_WORKSPACE", "1")
            .env("OMMD_MODEL", "stub")
            .env("NO_PROXY", "127.0.0.1")
            .env("TERM", "xterm-256color")
            .env("LC_ALL", "C.UTF-8");
        cmd
    }

    /// `ommd`，載入 MCP server，debug log 寫到 `debug.log`。
    pub fn ommd(&self, args: &[&str]) -> Command {
        let mut cmd = self.command(env!("CARGO_BIN_EXE_ommd"));
        cmd.arg("--mcp-config").arg(self.path("mcp.json")).arg("--debug-file").arg(self.path("debug.log")).args(args);
        cmd
    }

    pub fn serve(&self, replies: Vec<Value>) -> Arc<Stub> {
        Stub::serve_on(self.listener.try_clone().unwrap(), replies)
    }

    /// 互動 session：送出 `go`，模型依序回覆 `replies`。
    pub fn turn(&self, args: &[&str], replies: Vec<Value>) -> (Tui, Arc<Stub>) {
        let stub = self.serve(replies);
        let mut tui = Tui::spawn(self.ommd(&[&["--interactive"], args].concat()));
        tui.wait_for("❯ ");
        tui.send("go\r");
        (tui, stub)
    }

    /// MCP server 收到的 `tools/call` 參數。
    pub fn mcp_calls(&self) -> Vec<Value> {
        let log = std::fs::read_to_string(self.path("mcp.log")).unwrap_or_default();
        let all = log.lines().map(|l| serde_json::from_str::<Value>(l).unwrap());
        all.filter(|m| m["method"] == "tools/call").map(|m| m["params"]["arguments"].clone()).collect()
    }

    pub fn debug_log(&self) -> String {
        std::fs::read_to_string(self.path("debug.log")).unwrap()
    }
}

/// 在 PTY 上執行的程式；離開範圍時結束。
pub struct Tui {
    child: Child,
    master: File,
    out: Arc<Mutex<Vec<u8>>>,
}

impl Tui {
    pub fn spawn(mut cmd: Command) -> Self {
        let size = libc::winsize { ws_row: ROWS as u16, ws_col: COLS as u16, ws_xpixel: 0, ws_ypixel: 0 };
        let (mut master, mut slave) = (0, 0);
        // SAFETY: openpty 寫入兩個有效 fd，之後各由一個 File 擁有。
        let (master, slave) = unsafe {
            let null = std::ptr::null_mut::<libc::c_void>();
            assert_eq!(libc::openpty(&mut master, &mut slave, null.cast(), null.cast(), &size), 0);
            libc::fcntl(master, libc::F_SETFD, libc::FD_CLOEXEC);
            libc::fcntl(slave, libc::F_SETFD, libc::FD_CLOEXEC);
            (File::from_raw_fd(master), File::from_raw_fd(slave))
        };
        let out = Arc::new(Mutex::new(Vec::new()));
        let (mut reader, sink) = (master.try_clone().unwrap(), out.clone());
        std::thread::spawn(move || {
            let mut buf = [0u8; 65536];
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
        Self { child: cmd.spawn().unwrap(), master, out }
    }

    pub fn raw(&self) -> String {
        String::from_utf8_lossy(&self.out.lock().unwrap()).into_owned()
    }

    pub fn wait_for(&self, needle: &str) {
        let start = Instant::now();
        while !self.raw().contains(needle) {
            assert!(start.elapsed() < STEP, "等不到 {needle:?}；輸出：\n{:?}", self.raw());
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    pub fn send(&mut self, keys: &str) {
        self.master.write_all(keys.as_bytes()).unwrap();
    }

    /// 第一個提示：`Permission required for: ` 起、問題行之前的每一列。
    pub fn prompt(&self) -> Prompt {
        self.wait_for(ASK);
        let raw = self.raw();
        let end = raw.find(ASK).unwrap();
        let from = raw[..end].find(START).unwrap_or_else(|| panic!("提示之前沒有 {START:?}：{raw:?}")) + 2;
        Prompt(raw[from..end].split("\r\n").map(str::to_string).collect())
    }
}

impl Drop for Tui {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// 提示中問題行之前的每一列。
pub struct Prompt(pub Vec<String>);

impl Prompt {
    /// 去除折行與縮排後的文字。
    pub fn unfolded(&self) -> String {
        self.0.iter().map(|l| l.trim_start_matches(' ')).collect()
    }

    /// 問題前的最後 `n` 列。
    pub fn last(&self, n: usize) -> Vec<&str> {
        self.0[self.0.len() - n..].iter().map(String::as_str).collect()
    }
}

pub fn tool(name: &str, input: Value) -> Value {
    json!({"type": "tool_use", "id": "t1", "name": name, "input": input})
}

/// 呼叫 MCP 工具 `mcp__srv__send`。
pub fn send(input: Value) -> Value {
    tool("mcp__srv__send", input)
}

/// `request` 中的 tool_result。
pub fn tool_result(request: &Value) -> String {
    let blocks = request["messages"].as_array().unwrap().iter().filter_map(|m| m["content"].as_array()).flatten();
    blocks.filter(|b| b["type"] == "tool_result").last().expect("沒有 tool_result").to_string()
}
