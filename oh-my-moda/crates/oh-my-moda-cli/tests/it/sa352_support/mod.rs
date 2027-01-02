//! Harness for the SA-352 tests: `ommd -p` against a scripted Messages API and
//! `fixtures/sa352_mcp_server.py`.

mod pty;

pub use pty::Pty;

use serde_json::{json, Value};
use std::fs::File;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const STUB: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/sa352_mcp_server.py");
const DEADLINE: Duration = Duration::from_secs(60);
pub const DONE: &str = "SA352-DONE";

/// A stdio stub server whose `initialize` result declares `capabilities.prompts`
/// and lists the given prompts.
pub fn server(prompts: &[&str]) -> Value {
    let prompts_json = serde_json::to_string(prompts).unwrap();
    server_env(json!({
        "STUB_LOG": "/dev/null",
        "STUB_PROMPTS": prompts_json,
    }))
}

pub fn server_env(mut env: Value) -> Value {
    env["STUB_LOG"] = json!("/dev/null");
    json!({"command": "python3", "args": ["-I", STUB], "env": env})
}

/// The same stub, started `delay_secs` later.
pub fn delayed_server(delay_secs: u64, prompts: &[&str]) -> Value {
    let env = server(prompts)["env"].clone();
    json!({"command": "sh", "args": ["-c", format!("sleep {delay_secs}; exec python3 -I {STUB}")], "env": env})
}

pub fn mcp_servers(servers: &[(&str, Value)]) -> Value {
    let map: serde_json::Map<_, _> = servers.iter().map(|(n, s)| (n.to_string(), s.clone())).collect();
    json!({"mcpServers": map})
}

/// Isolated HOME, project and temporary directory, plus the model stub.
pub struct Sandbox {
    root: tempfile::TempDir,
    port: u16,
    requests: Arc<Mutex<Vec<Value>>>,
    env: Vec<(String, String)>,
}

impl Sandbox {
    pub fn new(servers: &[(&str, Value)], calls: &[(&str, Value)]) -> Self {
        let root = tempfile::tempdir().unwrap();
        for dir in ["home/.ommd", "proj", "tmp"] {
            std::fs::create_dir_all(root.path().join(dir)).unwrap();
        }
        let requests = Arc::new(Mutex::new(Vec::new()));
        let port = serve(calls, requests.clone());
        let sb = Self { root, port, requests, env: Vec::new() };
        sb.write("mcp.json", &mcp_servers(servers));
        sb.write("managed.json", &json!({}));
        sb
    }

    pub fn path(&self, name: &str) -> PathBuf {
        self.root.path().join(name)
    }

    pub fn write(&self, name: &str, content: &Value) {
        std::fs::write(self.path(name), content.to_string()).unwrap();
    }

    pub fn env(mut self, key: &str, value: &str) -> Self {
        self.env.push((key.into(), value.into()));
        self
    }

    fn command(&self, args: &[&str]) -> Command {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_ommd"));
        for (key, _) in std::env::vars() {
            if ["ANTHROPIC", "OMMD_", "OMD_", "CLAUDE", "MODA_", "MCP_"].iter().any(|p| key.starts_with(p)) {
                cmd.env_remove(key);
            }
        }
        cmd.current_dir(self.path("proj"))
            .env("HOME", self.path("home"))
            .env("TERM", "xterm")
            .env("NO_PROXY", "127.0.0.1")
            .env("OMMD_TMPDIR", self.path("tmp"))
            .env("OMMD_MEMORY_DIR", self.path("home"))
            .env("OMMD_MANAGED_SETTINGS_FILE", self.path("managed.json"))
            .env("OMMD_TRUST_WORKSPACE", "1")
            .env("OMMD_AUTH_TOKEN", "test-fake-token")
            .env("OMMD_MODEL", "moda")
            .env("OMMD_BASE_URL", format!("http://127.0.0.1:{}", self.port))
            .env("MCP_TIMEOUT", "20000")
            .envs(self.env.iter().cloned())
            .args(args);
        cmd
    }

    /// `-p` without `--mcp-config`; no assertion, returns (success, stdout, stderr).
    pub fn raw_plain(&self, extra: &[&str]) -> (bool, String, String) {
        self.run_raw(&[&["-p", "go"], extra].concat())
    }

    /// `-p` with `--mcp-config`; asserts success only, returns (stdout, stderr).
    /// The last element of `extra` is the prompt text; `-p` is placed immediately
    /// before it so leading flags (e.g. `--disable-slash-commands`) parse correctly.
    pub fn print_text(&self, extra: &[&str]) -> (String, String) {
        let config = self.path("mcp.json");
        let mut args = vec!["--mcp-config", config.to_str().unwrap()];
        let n = extra.len();
        for (i, &e) in extra.iter().enumerate() {
            if i == n - 1 {
                args.push("-p");
            }
            args.push(e);
        }
        let (ok, out, err) = self.run_raw(&args);
        assert!(ok, "stdout: {out}\nstderr: {err}");
        (out, err)
    }

    /// `-p` with `--mcp-config`; asserts stdout contains [`DONE`]; returns stderr.
    pub fn print(&self, extra: &[&str]) -> String {
        let config = self.path("mcp.json");
        let mut args = vec!["--mcp-config", config.to_str().unwrap()];
        let n = extra.len();
        for (i, &e) in extra.iter().enumerate() {
            if i == n - 1 {
                args.push("-p");
            }
            args.push(e);
        }
        let (ok, out, err) = self.run_raw(&args);
        assert!(ok && out.contains(DONE), "stdout: {out}\nstderr: {err}");
        err
    }

    /// `-p` with `--mcp-config`; no assertion, returns (success, stdout, stderr).
    pub fn raw_text(&self, extra: &[&str]) -> (bool, String, String) {
        let config = self.path("mcp.json");
        let mut args = vec!["--mcp-config", config.to_str().unwrap()];
        let n = extra.len();
        for (i, &e) in extra.iter().enumerate() {
            if i == n - 1 {
                args.push("-p");
            }
            args.push(e);
        }
        self.run_raw(&args)
    }

    /// `-p` without `--mcp-config`; asserts success only, returns (stdout, stderr).
    pub fn print_plain(&self, extra: &[&str]) -> (String, String) {
        let (ok, out, err) = self.raw_plain(extra);
        assert!(ok, "stdout: {out}\nstderr: {err}");
        (out, err)
    }

    fn run_raw(&self, extra: &[&str]) -> (bool, String, String) {
        let (out, err) = (self.path("stdout"), self.path("stderr"));
        let mut cmd = self.command(extra);
        cmd.stdin(Stdio::null()).stdout(File::create(&out).unwrap()).stderr(File::create(&err).unwrap());
        let mut child = Killed(cmd.spawn().unwrap());
        let started = Instant::now();
        let status = loop {
            if let Some(status) = child.0.try_wait().unwrap() {
                break status;
            }
            assert!(started.elapsed() < DEADLINE, "ommd -p did not finish");
            std::thread::sleep(Duration::from_millis(10));
        };
        let read = |path| String::from_utf8_lossy(&std::fs::read(path).unwrap()).into_owned();
        let (stdout, stderr) = (read(out), read(err));
        (status.success(), stdout, stderr)
    }

    /// An interactive session with the `--mcp-config` servers.
    pub fn interactive(&self) -> Pty {
        let config = self.path("mcp.json");
        Pty::spawn(self.command(&["--mcp-config", config.to_str().unwrap()]))
    }

    pub fn requests(&self) -> Vec<Value> {
        self.requests.lock().unwrap().clone()
    }

    pub fn systems(&self) -> Vec<String> {
        self.requests().iter().map(|r| r["system"].as_str().unwrap_or_default().to_string()).collect()
    }

    pub fn system(&self) -> String {
        let mut systems = self.systems();
        assert_eq!(systems.len(), 1);
        systems.remove(0)
    }

    /// Requests logged by the MCP stub server (one JSON line per request).
    pub fn mcp_log(&self) -> Vec<Value> {
        let log = self.path("mcp_stub.log");
        let mut env = self.env.iter().find(|(k, _)| k == "STUB_LOG");
        // STUB_LOG may point at a custom path; use it if set, else default.
        let path = env.map(|(_, v)| v.as_str()).unwrap_or("/dev/null");
        if path == "/dev/null" {
            return Vec::new();
        }
        std::fs::read_to_string(path)
            .ok()
            .map(|s| s.lines().filter_map(|l| serde_json::from_str(l).ok()).collect())
            .unwrap_or_default()
    }
}

/// A child process that does not outlive the test.
struct Killed(Child);

impl Drop for Killed {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn serve(calls: &[(&str, Value)], seen: Arc<Mutex<Vec<Value>>>) -> u16 {
    let script: Vec<Value> = calls
        .iter()
        .enumerate()
        .map(|(i, (name, input))| json!({"type": "tool_use", "id": format!("toolu_{i}"), "name": name, "input": input}))
        .collect();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let request = read_request(&mut stream);
            let (status, body) = if request["messages"].is_array() {
                let mut seen = seen.lock().unwrap();
                let call = script.get(seen.len()).cloned();
                seen.push(request);
                let stop = if call.is_some() { "tool_use" } else { "end_turn" };
                let block = call.unwrap_or_else(|| json!({"type": "text", "text": DONE}));
                let body = json!({
                    "id": "msg", "type": "message", "role": "assistant", "model": "mock", "content": [block],
                    "stop_reason": stop, "usage": {"input_tokens": 1, "output_tokens": 1}
                });
                ("200 OK", body.to_string())
            } else {
                ("404 Not Found", "{}".to_string())
            };
            let head = format!("HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}", body.len());
            let _ = write!(stream, "{head}\r\nconnection: close\r\n\r\n{body}");
        }
    });
    port
}

/// JSON body of one HTTP request (`Null` without a JSON body).
fn read_request(stream: &mut TcpStream) -> Value {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
    let (mut buf, mut tmp) = (Vec::new(), [0u8; 8192]);
    while let Ok(n @ 1..) = stream.read(&mut tmp) {
        buf.extend_from_slice(&tmp[..n]);
        let Some(head) = buf.windows(4).position(|w| w == b"\r\n\r\n") else { continue };
        let headers = String::from_utf8_lossy(&buf[..head]).to_lowercase();
        let length = headers.lines().find_map(|l| l.strip_prefix("content-length:")?.trim().parse().ok());
        if buf.len() >= head + 4 + length.unwrap_or(0usize) {
            return serde_json::from_slice(&buf[head + 4..]).unwrap_or(Value::Null);
        }
    }
    Value::Null
}
