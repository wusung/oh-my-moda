//! D-179 測試環境：HOME、cwd、managed 檔皆在 tempdir；模型與遠端 MCP 只用 127.0.0.1 stub 與假 token。

#[path = "../common/pty.rs"]
mod pty;

use serde_json::{json, Value};
use std::fs::File;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Child, Command, Output, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// 單一等待條件的上限（到時即失敗，不作為同步手段）。
const STEP: Duration = Duration::from_secs(60);
const FAKE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../oh-my-moda-mcp/tests/fixtures/fake_mcp_server.py");

pub type Bodies = Arc<Mutex<Vec<Value>>>;

fn read_body(stream: &mut TcpStream) -> Option<(bool, String)> {
    stream.set_read_timeout(Some(STEP)).ok()?;
    let (mut buf, mut tmp) = (Vec::new(), [0u8; 8192]);
    loop {
        let n = stream.read(&mut tmp).ok().filter(|n| *n > 0)?;
        buf.extend_from_slice(&tmp[..n]);
        let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") else { continue };
        let head = String::from_utf8_lossy(&buf[..pos]).into_owned();
        let len = head.lines().find_map(|l| l.to_ascii_lowercase().strip_prefix("content-length:")?.trim().parse().ok());
        if buf.len() >= pos + 4 + len.unwrap_or(0usize) {
            return Some((head.starts_with("POST "), String::from_utf8_lossy(&buf[pos + 4..]).into_owned()));
        }
    }
}

/// 記錄每個 POST 的 JSON，一律回文字 `done`。也用作遠端 MCP stub：只看有沒有收到請求。
pub fn start_stub() -> (u16, Bodies) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let bodies = Bodies::default();
    let shared = bodies.clone();
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let shared = shared.clone();
            std::thread::spawn(move || {
                let Some((post, body)) = read_body(&mut stream) else { return };
                let reply = if post {
                    json!({"id": "m", "type": "message", "role": "assistant", "model": "stub",
                           "content": [{"type": "text", "text": "done"}],
                           "stop_reason": "end_turn", "usage": {"input_tokens": 1, "output_tokens": 1}})
                } else {
                    json!({"data": [{"id": "stub"}]})
                };
                shared.lock().unwrap().push(serde_json::from_str(&body).unwrap_or(Value::Null));
                let reply = reply.to_string();
                let _ = write!(
                    stream,
                    "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{reply}",
                    reply.len()
                );
            });
        }
/// 檢查請求中的 tools 是否包含 mcp__<name>__ 工具。
fn has_server(body: &Value, name: &str) -> bool {
    let Some(tools) = body["tools"].as_array() else { return false };
    tools.iter().any(|t| t["name"].as_str().is_some_and(|n| n.starts_with(&format!("mcp__{name}__"))))
}

    });
    (port, bodies)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ui {
    Print,
    Tui,
}

pub struct Sandbox {
    _dir: tempfile::TempDir,
    pub root: PathBuf,
}

/// 一次會話：`stderr` 在互動模式為整個畫面。
pub struct Run {
    pub stdout: String,
    pub stderr: String,
    /// 第一個對話請求中的 MCP 工具名稱。
    pub mcp_tools: Vec<String>,
}

impl Sandbox {
    /// 預設：managed 檔禁止 `bad`，使用者層有 `bad`、`ok` 兩個伺服器。
    pub fn new() -> Self {
        let s = Self::without_servers();
        let servers = json!({"mcpServers": {"bad": s.server("bad"), "ok": s.server("ok")}});
        s.put("home/.claude.json", servers);
        s
    }

    pub fn without_servers() -> Self {
        let dir = tempfile::Builder::new().prefix("ommd-d179-").tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        for d in ["home/.ommd", "proj/.claude", "mem"] {
            std::fs::create_dir_all(root.join(d)).unwrap();
        }
        let s = Self { _dir: dir, root };
        s.put("managed.json", DENY_BAD);
        s
    }

    pub fn put(&self, rel: &str, text: impl ToString) {
        let path = self.root.join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text.to_string()).unwrap();
    }

    pub fn path(&self, rel: &str) -> String {
        self.root.join(rel).display().to_string()
    }

    /// 啟動時寫入 `ran-<tag>` 的 stdio 伺服器。
    pub fn server(&self, tag: &str) -> Value {
        json!({"type": "stdio", "command": "python3", "args": ["-I", FAKE],
               "env": {"FAKE_MCP_SPAWN_LOG": self.path(&format!("ran-{tag}"))}})
    }

    /// `tag` 有沒有啟動過；讀取後清除標記。
    pub fn took(&self, tag: &str) -> bool {
        std::fs::remove_file(self.root.join(format!("ran-{tag}"))).is_ok()
    }

    pub fn command(&self, port: u16) -> Command {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_ommd"));
        cmd.current_dir(self.root.join("proj"))
            .env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("HOME", self.root.join("home"))
            .env("OMMD_SESSIONS_DIR", self.root.join("sessions"))
            .env("OMMD_MEMORY_DIR", self.root.join("mem"))
            .env("OMMD_MANAGED_SETTINGS_FILE", self.root.join("managed.json"))
            .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
            .env("OMMD_AUTH_TOKEN", "test-fake-token")
            .env("OMMD_MODEL", "stub")
            .env("NO_PROXY", "127.0.0.1")
            .env("TERM", "xterm-256color")
            .env("LC_ALL", "C.UTF-8")
            .stdin(Stdio::null());
        cmd
    }

    /// `ommd <args>`（子命令）。
    pub fn cli(&self, args: &[&str]) -> Output {
        self.command(1).args(args).output().expect("spawn ommd")
    }

    /// 送一則訊息並等模型回覆。
    pub fn session(&self, ui: Ui, args: &[&str], expected_server: Option<&str>) -> Run {
        let (port, bodies) = start_stub();
        let mut cmd = self.command(port);
        cmd.args(args);
        let (stdout, stderr) = match ui {
            Ui::Print => {
                let out = cmd.args(["-p", "go"]).output().expect("spawn ommd");
                let text = |b: &[u8]| String::from_utf8_lossy(b).into_owned();
                assert!(out.status.success(), "{}", text(&out.stderr));
                (text(&out.stdout), text(&out.stderr))
            }
            Ui::Tui => {
                cmd.arg("--interactive").env("OMMD_TRUST_WORKSPACE", "1");
                (String::new(), Tui::spawn(cmd).one_turn(&bodies, expected_server))
            }
        };
        let bodies = bodies.lock().unwrap();
        let tools = bodies.iter().find_map(|b| {
            match expected_server {
                Some(name) => {
                    if has_server(b, name) {
                        Some(b["tools"].as_array().unwrap().clone())
                    } else {
                        None
                    }
                }
                None => b["tools"].as_array().cloned(),
            }
        }).expect("對話請求應含工具清單");
        let names = tools.iter().filter_map(|t| t["name"].as_str());
        let mcp_tools = names.filter(|n| n.starts_with("mcp__")).map(str::to_string).collect();
        Run { stdout, stderr, mcp_tools }
    }
}

pub const DENY_BAD: &str = r#"{"deniedMcpServers":[{"serverName":"bad"}]}"#;

/// 在 PTY 上執行的互動 ommd。
struct Tui {
    child: Child,
    master: File,
    out: Arc<Mutex<Vec<u8>>>,
}

impl Tui {
    fn spawn(mut cmd: Command) -> Self {
        let (master, slave) = pty::open(Some((200, 40)));
        let out = Arc::new(Mutex::new(Vec::new()));
        let (mut source, sink) = (master.try_clone().unwrap(), out.clone());
        std::thread::spawn(move || {
            let mut buf = [0u8; 4096];
            while let Ok(n @ 1..) = source.read(&mut buf) {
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

    fn screen(&self) -> String {
        String::from_utf8_lossy(&self.out.lock().unwrap()).into_owned()
    }

    fn wait(&self, what: &str, done: impl Fn(&str) -> bool) {
        let start = Instant::now();
        while !done(&self.screen()) {
            assert!(start.elapsed() < STEP, "等不到：{what}\n{}", self.screen());
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    /// 等提示字元、送出一則訊息、等對話請求到達 stub；回傳畫面。
    /// 當 `expected_server` 為 `Some(name)` 時，重複送 `go` 直到某個請求的 `tools` 含 `mcp__<name>__`。
    fn one_turn(&mut self, bodies: &Bodies, expected_server: Option<&str>) -> String {
        self.wait("提示字元", |s| s.contains("❯ "));
        let start = Instant::now();
        loop {
            let before = bodies.lock().unwrap().len();
            drop(bodies.lock().unwrap());
            self.master.write_all(b"go\r").unwrap();
            // 等請求數增加
            self.wait("對話請求", |s| {
                let bs = bodies.lock().unwrap();
                let has_more = bs.len() > before;
                drop(bs);
                has_more || s.contains("❯ ")
            });
            // 檢查是否有該伺服器的請求
            let found = {
                let bs = bodies.lock().unwrap();
                bs.iter().skip(before).any(|b| match expected_server {
                    Some(name) => has_server(b, name),
                    None => true,
                })
            };
            if found || expected_server.is_none() {
                break;
            }
            // 還沒有，等回到提示字元再送
            if start.elapsed() >= STEP {
                panic!("one_turn 逾時：未收到 {expected_server:?} 伺服器\n{}", self.screen());
            }
            self.wait("提示字元", |s| s.contains("❯ "));
        }
        self.screen()
    }
}

impl Drop for Tui {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
