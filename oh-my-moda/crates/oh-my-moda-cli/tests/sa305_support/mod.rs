//! SA-305 test harness: `ommd -p` against a 127.0.0.1 fake Messages endpoint
//! (random token; every request body recorded) with stub stdio MCP servers
//! (`fixtures/sa305_stub_mcp.py`). HOME, memory and settings are temp dirs.
#![allow(dead_code)]

use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub const BIN: &str = env!("CARGO_BIN_EXE_ommd");
pub const STUB: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/sa305_stub_mcp.py");

/// Result of one `ommd -p` run.
pub struct Out {
    pub success: bool,
    pub code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
    /// Request bodies received by the fake endpoint, in order.
    pub requests: Vec<Value>,
    /// `tools/call` frames received by each stub (server → [{name, arguments}]).
    pub calls: Vec<(String, Value)>,
    pub elapsed: Duration,
}

impl Out {
    /// Tool names offered in request `idx`.
    pub fn tool_names(&self, idx: usize) -> Vec<String> {
        self.tools(idx).iter().filter_map(|t| t["name"].as_str().map(str::to_string)).collect()
    }

    /// Tool definitions offered in request `idx`.
    pub fn tools(&self, idx: usize) -> Vec<Value> {
        let req = self.requests.get(idx).unwrap_or_else(|| panic!("no request #{idx}; stderr: {}", self.stderr));
        req["tools"].as_array().cloned().unwrap_or_default()
    }

    /// The definition of `name` in request `idx`.
    pub fn tool(&self, idx: usize, name: &str) -> Value {
        self.tools(idx)
            .into_iter()
            .find(|t| t["name"] == json!(name))
            .unwrap_or_else(|| panic!("{name} not offered in request #{idx}: {:?}", self.tool_names(idx)))
    }

    /// `tool_result` blocks of request `idx`.
    pub fn tool_results(&self, idx: usize) -> Vec<Value> {
        let mut out = Vec::new();
        for msg in self.requests[idx]["messages"].as_array().into_iter().flatten() {
            for block in msg["content"].as_array().into_iter().flatten() {
                if block["type"] == json!("tool_result") {
                    out.push(block.clone());
                }
            }
        }
        out
    }

    pub fn mcp_names(&self, idx: usize) -> Vec<String> {
        self.tool_names(idx).into_iter().filter(|n| n.starts_with("mcp__")).collect()
    }
}

pub fn tool_use(name: &str, input: Value) -> String {
    json!({
        "id": "msg_mock", "type": "message", "role": "assistant", "model": "mock",
        "content": [{"type": "tool_use", "id": "toolu_1", "name": name, "input": input}],
        "stop_reason": "tool_use", "usage": {"input_tokens": 1, "output_tokens": 1}
    })
    .to_string()
}

pub fn text(t: &str) -> String {
    json!({
        "id": "msg_mock", "type": "message", "role": "assistant", "model": "mock",
        "content": [{"type": "text", "text": t}],
        "stop_reason": "end_turn", "usage": {"input_tokens": 1, "output_tokens": 1}
    })
    .to_string()
}

/// Stub server entry; `env` adds STUB_* variables.
pub fn stub(env: Value) -> Value {
    json!({"command": "python3", "args": ["-I", STUB], "env": env})
}

/// Fake Messages endpoint: answers with `responses` in order and records bodies.
fn start_mock(responses: Vec<String>) -> (u16, Arc<Mutex<Vec<Value>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let bodies = Arc::new(Mutex::new(Vec::new()));
    let sink = bodies.clone();
    std::thread::spawn(move || {
        for (idx, stream) in listener.incoming().take(16).enumerate() {
            let Ok(mut stream) = stream else { break };
            let _ = stream.set_read_timeout(Some(Duration::from_secs(20)));
            let body = read_body(&mut stream);
            sink.lock().unwrap().push(serde_json::from_str(&body).unwrap_or(Value::Null));
            let reply = responses.get(idx).cloned().unwrap_or_else(|| text("(mock script exhausted)"));
            let resp = format!(
                "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
                reply.len(),
                reply
            );
            let _ = stream.write_all(resp.as_bytes());
        }
    });
    (port, bodies)
}

fn read_body(stream: &mut std::net::TcpStream) -> String {
    let mut buf = Vec::new();
    let mut tmp = [0u8; 16384];
    loop {
        match stream.read(&mut tmp) {
            Ok(0) | Err(_) => return String::new(),
            Ok(n) => buf.extend_from_slice(&tmp[..n]),
        }
        let Some(head_end) = buf.windows(4).position(|w| w == b"\r\n\r\n") else { continue };
        let head = String::from_utf8_lossy(&buf[..head_end]).to_ascii_lowercase();
        let len = head
            .lines()
            .find_map(|l| l.strip_prefix("content-length:").map(|v| v.trim().parse().unwrap_or(0)))
            .unwrap_or(0usize);
        if buf.len() >= head_end + 4 + len {
            return String::from_utf8_lossy(&buf[head_end + 4..head_end + 4 + len]).into_owned();
        }
    }
}

fn random_token() -> String {
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
    format!("sa305-{}-{nanos:x}", std::process::id())
}

/// Give every stub server a call log under `dir`; returns (server, log path).
fn add_call_logs(servers: &mut Value, dir: &Path) -> Vec<(String, PathBuf)> {
    let mut logs = Vec::new();
    for (name, entry) in servers.as_object_mut().unwrap() {
        if entry["args"].get(1) == Some(&json!(STUB)) {
            let log = dir.join(format!("calls-{}.log", name.replace(|c: char| !c.is_ascii_alphanumeric(), "_")));
            entry["env"]["STUB_CALL_LOG"] = json!(log.to_str().unwrap());
            logs.push((name.clone(), log));
        }
    }
    logs
}

/// Run `ommd -p <prompt> --mcp-config <servers> <extra…>` with `env` and an
/// optional settings file body.
pub fn run(mut servers: Value, responses: Vec<String>, extra: &[&str], env: &[(&str, &str)], settings: Option<Value>) -> Out {
    let work = tempfile::tempdir().unwrap();
    let home = tempfile::tempdir().unwrap();
    let logs = add_call_logs(&mut servers, work.path());
    let cfg = work.path().join("mcp.json");
    std::fs::write(&cfg, json!({"mcpServers": servers}).to_string()).unwrap();
    let settings_file = work.path().join("settings.json");
    std::fs::write(&settings_file, settings.unwrap_or_else(|| json!({})).to_string()).unwrap();
    let (port, bodies) = start_mock(responses);
    let mut cmd = Command::new(BIN);
    cmd.current_dir(work.path())
        .env("HOME", home.path())
        .env("OMMD_MEMORY_DIR", work.path().join("memory"))
        .env("OMMD_SETTINGS_FILE", &settings_file)
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_AUTH_TOKEN", random_token())
        // D-064：ommd 不再有預設模型，未指定時會向 mock 取模型清單而失敗。
        .env("OMMD_MODEL", "moda")
        .env_remove("OMMD_API_KEY")
        .env_remove("MODA_API_KEY")
        .env_remove("OMMD_DEBUG")
        .env_remove("MCP_TIMEOUT")
        .args(["-p", "use the MCP tools", "--mcp-config"])
        .arg(&cfg)
        .args(extra)
        .stdin(Stdio::null());
    for (k, v) in env {
        cmd.env(k, v);
    }
    let started = std::time::Instant::now();
    let output = cmd.output().unwrap();
    let elapsed = started.elapsed();
    let mut calls = Vec::new();
    for (server, log) in logs {
        for line in std::fs::read_to_string(&log).unwrap_or_default().lines() {
            calls.push((server.clone(), serde_json::from_str(line).unwrap()));
        }
    }
    let requests = bodies.lock().unwrap().clone();
    Out {
        success: output.status.success(),
        code: output.status.code(),
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        requests,
        calls,
        elapsed,
    }
}
