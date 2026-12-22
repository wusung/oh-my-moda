//! Harness for the SA-305 tests: `ommd -p` against a scripted 127.0.0.1
//! Messages API and `fixtures/sa305_mcp_server.py`.

use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const STUB: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/sa305_mcp_server.py");

pub struct Run {
    /// Bodies of the `/v1/messages` requests, in order.
    pub requests: Vec<Value>,
    pub stdout: String,
    pub stderr: String,
    pub ok: bool,
    pub elapsed: Duration,
    dir: tempfile::TempDir,
}

impl Run {
    /// Sorted names of the MCP-related tools offered in request `i`.
    pub fn mcp_tools(&self, i: usize) -> Vec<String> {
        let mut names: Vec<String> = self.tool_names(i).into_iter().filter(|n| n.to_lowercase().contains("mcp")).collect();
        names.sort();
        names
    }

    /// Names of all tools offered in request `i`, in request order.
    pub fn tool_names(&self, i: usize) -> Vec<String> {
        let tools = self.requests[i]["tools"].as_array().cloned().unwrap_or_default();
        tools.iter().map(|t| t["name"].as_str().unwrap().to_string()).collect()
    }

    /// Requests that server `name` received for `method`.
    pub fn received(&self, name: &str, method: &str) -> Vec<Value> {
        let log = std::fs::read_to_string(self.dir.path().join(format!("{name}.log"))).unwrap_or_default();
        let all = log.lines().map(|l| serde_json::from_str::<Value>(l).unwrap());
        all.filter(|m| m["method"] == method).collect()
    }

    /// The `tool_result` block answering the last scripted call before request `i`.
    pub fn tool_result(&self, i: usize) -> Value {
        let messages = self.requests[i]["messages"].as_array().unwrap();
        let blocks = messages.iter().rev().filter_map(|m| m["content"].as_array()).flatten();
        blocks.filter(|b| b["type"] == "tool_result").next().cloned().unwrap_or(Value::Null)
    }
}

/// A stub server entry; `env` holds its `STUB_*` variables.
pub fn stub(env: Value) -> Value {
    json!({"command": "python3", "args": ["-I", STUB], "env": env})
}

/// Run `ommd -p` with `servers` (name → entry); the model makes `calls`
/// (tool name, input) one per turn and then answers `SA305-DONE`.
pub fn run(servers: &[(&str, Value)], calls: &[(&str, Value)], extra: &[&str]) -> Run {
    run_with(servers, calls, extra, json!({}))
}

/// Like [`run`] with the project's `.claude/settings.json`.
pub fn run_with(servers: &[(&str, Value)], calls: &[(&str, Value)], extra: &[&str], settings: Value) -> Run {
    run_timeout(servers, calls, extra, settings, 20_000)
}

/// Like [`run_with`] with `MCP_TIMEOUT` in milliseconds.
pub fn run_timeout(
    servers: &[(&str, Value)],
    calls: &[(&str, Value)],
    extra: &[&str],
    settings: Value,
    mcp_timeout: u32,
) -> Run {
    let dir = tempfile::tempdir().unwrap();
    let home = tempfile::tempdir().unwrap();
    let mut map = serde_json::Map::new();
    for (name, entry) in servers {
        let mut entry = entry.clone();
        if entry["env"].is_object() {
            entry["env"]["STUB_LOG"] = json!(dir.path().join(format!("{name}.log")));
        }
        map.insert(name.to_string(), entry);
    }
    let config = dir.path().join("mcp.json");
    std::fs::write(&config, json!({"mcpServers": map}).to_string()).unwrap();
    std::fs::create_dir_all(dir.path().join(".claude")).unwrap();
    std::fs::write(dir.path().join(".claude/settings.json"), settings.to_string()).unwrap();

    let mut script: Vec<Value> = calls
        .iter()
        .enumerate()
        .map(|(i, (name, input))| json!({"type": "tool_use", "id": format!("toolu_{i}"), "name": name, "input": input}))
        .collect();
    script.push(json!({"type": "text", "text": "SA305-DONE"}));
    let seen = Arc::new(Mutex::new(Vec::new()));
    let port = serve(script, seen.clone());

    let started = Instant::now();
    let out = Command::new(env!("CARGO_BIN_EXE_ommd"))
        .current_dir(dir.path())
        .env("HOME", home.path())
        .env("OMMD_MEMORY_DIR", home.path())
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_MODEL", "moda")
        .env("MCP_TIMEOUT", mcp_timeout.to_string())
        .env_remove("MCP_TOOL_TIMEOUT")
        .env_remove("OMMD_API_KEY")
        .env_remove("MODA_API_KEY")
        .env_remove("OMMD_SETTINGS_FILE")
        .env_remove("OMMD_SETTING_SOURCES")
        .env_remove("OMMD_MANAGED_SETTINGS_FILE")
        .args(["-p", "go", "--mcp-config"])
        .arg(&config)
        .args(extra)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    let elapsed = started.elapsed();
    let requests = seen.lock().unwrap().clone();
    Run {
        requests,
        stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
        ok: out.status.success(),
        elapsed,
        dir,
    }
}

fn serve(script: Vec<Value>, seen: Arc<Mutex<Vec<Value>>>) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        let mut turn = 0;
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { break };
            let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
            let request = read_request(&mut stream);
            let (status, body) = if request["messages"].is_array() {
                seen.lock().unwrap().push(request);
                let block = script.get(turn).or(script.last()).unwrap();
                turn += 1;
                let stop = if block["type"] == "tool_use" { "tool_use" } else { "end_turn" };
                ("200 OK", json!({
                    "id": "msg", "type": "message", "role": "assistant", "model": "mock", "content": [block],
                    "stop_reason": stop, "usage": {"input_tokens": 1, "output_tokens": 1}
                }))
            } else {
                ("404 Not Found", json!({}))
            };
            let body = body.to_string();
            let _ = write!(
                stream,
                "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                body.len()
            );
        }
    });
    port
}

/// JSON body of one HTTP request (`Null` without a JSON body).
fn read_request(stream: &mut TcpStream) -> Value {
    let mut buf = Vec::new();
    let mut tmp = [0u8; 8192];
    loop {
        if let Some(head) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            let headers = String::from_utf8_lossy(&buf[..head]).to_lowercase();
            let len = headers.lines().find_map(|l| l.strip_prefix("content-length:")?.trim().parse().ok()).unwrap_or(0usize);
            if buf.len() >= head + 4 + len {
                return serde_json::from_slice(&buf[head + 4..]).unwrap_or(Value::Null);
            }
        }
        match stream.read(&mut tmp) {
            Ok(0) | Err(_) => return Value::Null,
            Ok(n) => buf.extend_from_slice(&tmp[..n]),
        }
    }
}
