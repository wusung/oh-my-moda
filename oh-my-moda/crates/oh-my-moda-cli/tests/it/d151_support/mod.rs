//! D-151 測試共用：隔離的 HOME 與專案、假金鑰、127.0.0.1 的模型與遠端 MCP stub、
//! 記錄收到內容的 stdio 伺服器（`fixtures/d151_mcp_server.py`）。所有子行程都有逾時。
#![allow(dead_code)]

use serde_json::{json, Map, Value};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub const SERVER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/d151_mcp_server.py");
pub const DONE: &str = "D151-DONE";
const DEADLINE: Duration = Duration::from_secs(90);

pub struct Sandbox {
    root: tempfile::TempDir,
    env: Vec<(String, String)>,
}

/// 一次執行的結果。
pub struct Run {
    pub ok: bool,
    pub stdout: String,
    pub stderr: String,
}

impl Run {
    pub fn all(&self) -> String {
        format!("{}\n{}", self.stdout, self.stderr)
    }

    /// `mcp list` 是否列出伺服器 `name`（行首為名稱）。
    pub fn lists(&self, name: &str) -> bool {
        self.stdout.lines().any(|l| l.split_whitespace().next() == Some(name))
    }
}

impl Sandbox {
    pub fn new() -> Self {
        let sb = Self { root: tempfile::tempdir().unwrap(), env: Vec::new() };
        for dir in ["home", "proj", "rec", "memory", "sessions"] {
            std::fs::create_dir_all(sb.path(dir)).unwrap();
        }
        sb.write("managed.json", &json!({}));
        sb
    }

    pub fn path(&self, rel: &str) -> PathBuf {
        self.root.path().canonicalize().unwrap().join(rel)
    }

    pub fn write(&self, rel: &str, value: &Value) {
        let path = self.path(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, value.to_string()).unwrap();
    }

    pub fn read(&self, rel: &str) -> String {
        std::fs::read_to_string(self.path(rel)).unwrap()
    }

    pub fn var(mut self, name: &str, value: &str) -> Self {
        self.set(name, value);
        self
    }

    pub fn set(&mut self, name: &str, value: &str) {
        self.env.retain(|(n, _)| n != name);
        self.env.push((name.to_string(), value.to_string()));
    }

    /// user scope 的伺服器。
    pub fn user(&self, servers: Value) {
        self.write("home/.claude.json", &json!({ "mcpServers": servers }));
    }

    pub fn local(&self, servers: Value) {
        let key = self.path("proj").display().to_string();
        self.write("home/.ommd.json", &json!({"projects": {key: {"mcpServers": servers}}}));
    }

    pub fn project(&self, servers: Value) {
        self.write("proj/.mcp.json", &json!({ "mcpServers": servers }));
    }

    /// 只含固定變數與 [`Sandbox::var`] 的環境。
    pub fn command(&self, args: &[&str]) -> Command {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_ommd"));
        cmd.env_clear()
            .current_dir(self.path("proj"))
            .env("PATH", std::env::var("PATH").unwrap())
            .env("HOME", self.path("home"))
            .env("TERM", "xterm")
            .env("LC_ALL", "C.UTF-8")
            .env("NO_PROXY", "127.0.0.1")
            .env("D151_DIR", self.path("rec"))
            .env("OMMD_MEMORY_DIR", self.path("memory"))
            .env("OMMD_SESSIONS_DIR", self.path("sessions"))
            .env("OMMD_MANAGED_SETTINGS_FILE", self.path("managed.json"))
            .env("OMMD_MODEL", "moda")
            .envs(self.env.iter().map(|(k, v)| (k, v)))
            .stdin(Stdio::null())
            .args(args);
        cmd
    }

    pub fn run(&self, args: &[&str]) -> Run {
        finish(self.command(args))
    }

    pub fn list(&self) -> Run {
        let run = self.run(&["mcp", "list"]);
        assert!(run.ok, "mcp list 失敗：{}", run.all());
        run
    }

    /// `ommd -p`；模型依序呼叫 `calls`，最後回答 [`DONE`]。回傳結果與模型收到的全部請求。
    pub fn print(&self, extra: &[&str], calls: &[&str]) -> (Run, String) {
        let model = Model::start(calls);
        let mut cmd = self.command(&["-p", "go", "--permission-prompts", "auto"]);
        cmd.args(extra).env("OMMD_BASE_URL", format!("http://127.0.0.1:{}", model.port));
        if !self.env.iter().any(|(n, _)| n == "OMMD_AUTH_TOKEN") {
            cmd.env("OMMD_AUTH_TOKEN", "test-model-token");
        }
        let run = finish(cmd);
        assert!(run.ok && run.stdout.contains(DONE), "-p 失敗：{}", run.all());
        let seen = model.seen.lock().unwrap().join("\n");
        (run, seen)
    }

    pub fn started(&self, label: &str) -> bool {
        self.path(&format!("rec/{label}.json")).exists()
    }

    /// 等伺服器 `label` 啟動並寫好記錄檔；互動模式在背景啟動伺服器，提示符出現時可能還沒寫好。
    pub fn wait_started(&self, label: &str) {
        let start = Instant::now();
        while !self.started(label) {
            assert!(start.elapsed() < Duration::from_secs(60), "伺服器 {label} 沒有啟動");
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    /// 取出（並刪除）stdio 伺服器 `label` 收到的 (argv, 環境)。
    pub fn take(&self, label: &str) -> (Vec<String>, Map<String, Value>) {
        let path = self.path(&format!("rec/{label}.json"));
        let text = std::fs::read_to_string(&path).unwrap_or_else(|_| panic!("伺服器 {label} 沒有啟動"));
        std::fs::remove_file(path).unwrap();
        let v: Value = serde_json::from_str(&text).unwrap();
        let argv = v["argv"].as_array().unwrap().iter().map(|a| a.as_str().unwrap().to_string()).collect();
        (argv, v["env"].as_object().unwrap().clone())
    }
}

/// 記錄用 stdio 伺服器的設定。
pub fn stdio(label: &str, args: &[&str], env: Value) -> Value {
    let args: Vec<&str> = ["-I", SERVER, label].into_iter().chain(args.iter().copied()).collect();
    json!({"type": "stdio", "command": "python3", "args": args, "env": env})
}

pub fn http(url: &str, headers: Value) -> Value {
    json!({"type": "http", "url": url, "headers": headers})
}

/// 執行到結束；逾時就終止並失敗。
fn finish(mut cmd: Command) -> Run {
    let mut child = cmd.stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    let drain = |mut r: Box<dyn Read + Send>| {
        std::thread::spawn(move || {
            let mut buf = Vec::new();
            let _ = r.read_to_end(&mut buf);
            String::from_utf8_lossy(&buf).into_owned()
        })
    };
    let out = drain(Box::new(child.stdout.take().unwrap()));
    let err = drain(Box::new(child.stderr.take().unwrap()));
    let status = wait(&mut child);
    Run { ok: status, stdout: out.join().unwrap(), stderr: err.join().unwrap() }
}

fn wait(child: &mut Child) -> bool {
    let start = Instant::now();
    loop {
        if let Some(status) = child.try_wait().unwrap() {
            return status.success();
        }
        if start.elapsed() > DEADLINE {
            let _ = child.kill();
            let _ = child.wait();
            panic!("ommd 逾時");
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// 一個 HTTP 請求：請求行、標頭（保留原大小寫）、本體。
#[derive(Clone, Debug)]
pub struct Request {
    pub target: String,
    pub headers: Vec<(String, String)>,
    pub body: String,
}

/// 健康檢查與會話都先以 `server/discover` 探測，再送 `initialize` 與 `notifications/initialized`（REQ-319 FR-319-01）；
/// 計數「連線次數」時只看 `initialize`。
pub fn initializes(seen: &[Request]) -> Vec<&Request> {
    seen.iter().filter(|r| r.body.contains("\"method\":\"initialize\"")).collect()
}

impl Request {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.iter().find(|(n, _)| n.eq_ignore_ascii_case(name)).map(|(_, v)| v.as_str())
    }
}

fn read_request(stream: &mut TcpStream) -> Option<Request> {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
    let (mut buf, mut tmp) = (Vec::new(), [0u8; 8192]);
    loop {
        if let Some(end) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            let head = String::from_utf8_lossy(&buf[..end]).into_owned();
            let mut lines = head.lines();
            let target = lines.next()?.split(' ').nth(1)?.to_string();
            let headers: Vec<(String, String)> =
                lines.filter_map(|l| l.split_once(':')).map(|(n, v)| (n.to_string(), v.trim().to_string())).collect();
            let mut req = Request { target, headers, body: String::new() };
            let len: usize = req.header("content-length").and_then(|v| v.parse().ok()).unwrap_or(0);
            if buf.len() >= end + 4 + len {
                req.body = String::from_utf8_lossy(&buf[end + 4..]).into_owned();
                return Some(req);
            }
        }
        match stream.read(&mut tmp) {
            Ok(n @ 1..) => buf.extend_from_slice(&tmp[..n]),
            _ => return None,
        }
    }
}

fn respond(stream: &mut TcpStream, status: &str, extra: &str, body: &str) {
    let len = body.len();
    let _ = write!(
        stream,
        "HTTP/1.1 {status}\r\ncontent-type: application/json\r\n{extra}content-length: {len}\r\nconnection: close\r\n\r\n{body}"
    );
}

/// 遠端 MCP stub：記錄每個請求，回覆 initialize 成功；`redirect` 有值時改回 307。
pub struct Remote {
    pub port: u16,
    seen: Arc<Mutex<Vec<Request>>>,
}

impl Remote {
    pub fn start() -> Self {
        Self::serve(None)
    }

    pub fn redirecting(to: String) -> Self {
        Self::serve(Some(to))
    }

    fn serve(redirect: Option<String>) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let seen = Arc::new(Mutex::new(Vec::new()));
        let sink = seen.clone();
        std::thread::spawn(move || {
            for mut stream in listener.incoming().flatten() {
                let Some(req) = read_request(&mut stream) else { continue };
                // `initialize` 不一定是第一個請求（之前先送 `server/discover`），要回覆它自己的 id。
                let id = match serde_json::from_str::<Value>(&req.body) {
                    Ok(body) if body["method"] == "initialize" => body["id"].clone(),
                    _ => json!(1),
                };
                let result = json!({"jsonrpc": "2.0", "id": id, "result": {"protocolVersion": "2025-11-25", "capabilities": {}}});
                sink.lock().unwrap().push(req);
                match &redirect {
                    Some(to) => respond(&mut stream, "307 Temporary Redirect", &format!("location: {to}\r\n"), ""),
                    // 健康檢查與會話都要求 initialize 回傳協定版本（REQ-319 FR-319-01）。
                    None => respond(&mut stream, "200 OK", "", &result.to_string()),
                }
            }
        });
        Self { port, seen }
    }

    pub fn base(&self) -> String {
        format!("http://127.0.0.1:{}", self.port)
    }

    pub fn take(&self) -> Vec<Request> {
        std::mem::take(&mut *self.seen.lock().unwrap())
    }
}

/// 模型 stub：依序呼叫工具，最後回答 [`DONE`]。
pub struct Model {
    pub port: u16,
    pub seen: Arc<Mutex<Vec<String>>>,
}

impl Model {
    pub fn start(calls: &[&str]) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let seen = Arc::new(Mutex::new(Vec::new()));
        let sink = seen.clone();
        let mut calls: std::collections::VecDeque<String> = calls.iter().map(|c| c.to_string()).collect();
        std::thread::spawn(move || {
            for mut stream in listener.incoming().flatten() {
                let Some(req) = read_request(&mut stream) else { continue };
                if !req.body.contains("\"messages\"") {
                    respond(&mut stream, "404 Not Found", "", "{}");
                    continue;
                }
                sink.lock().unwrap().push(req.body);
                let (block, stop) = match calls.pop_front() {
                    Some(name) => {
                        let id = format!("toolu_{}", calls.len());
                        (json!({"type": "tool_use", "id": id, "name": name, "input": {}}), "tool_use")
                    }
                    None => (json!({"type": "text", "text": DONE}), "end_turn"),
                };
                let body = json!({"id": "msg", "type": "message", "role": "assistant", "model": "mock", "content": [block],
                                  "stop_reason": stop, "usage": {"input_tokens": 1, "output_tokens": 1}});
                respond(&mut stream, "200 OK", "", &body.to_string());
            }
        });
        Self { port, seen }
    }
}

/// 沒有程式監聽的連接埠：`:0` 不會配到埠 1，並行測試不會佔用。
pub fn closed_port() -> u16 {
    1
}

