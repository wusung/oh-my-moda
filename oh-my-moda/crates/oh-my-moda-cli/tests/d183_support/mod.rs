//! Harness for the D-183 tests: `ommd -p` in a temporary project and HOME against a
//! scripted 127.0.0.1 Messages API. The model makes one tool call, then answers `D183-DONE`.

use serde_json::{Value, json};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub struct Project {
    root: tempfile::TempDir,
}

impl Project {
    pub fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        for dir in ["home", "work/.claude"] {
            std::fs::create_dir_all(root.path().join(dir)).unwrap();
        }
        Self { root }
    }

    /// Absolute path of `name` in the project directory.
    pub fn path(&self, name: &str) -> PathBuf {
        self.root.path().canonicalize().unwrap().join("work").join(name)
    }

    /// The temporary HOME.
    pub fn home(&self) -> PathBuf {
        self.root.path().canonicalize().unwrap().join("home")
    }

    pub fn abs(&self, name: &str) -> String {
        self.path(name).to_str().unwrap().to_string()
    }

    pub fn put(&self, name: &str, content: &str) {
        std::fs::write(self.path(name), content).unwrap();
    }

    /// Content of `name`; `None` when the file does not exist.
    pub fn get(&self, name: &str) -> Option<String> {
        std::fs::read_to_string(self.path(name)).ok()
    }

    /// Run one call of `tool` and return its `tool_result` block as text.
    pub fn call(&self, tool: &str, input: Value, settings: Value, extra: &[&str]) -> String {
        self.put(".claude/settings.json", &settings.to_string());
        let requests = Arc::new(Mutex::new(Vec::new()));
        let block = json!({"type": "tool_use", "id": "toolu_1", "name": tool, "input": input});
        let port = serve(block, requests.clone());
        let home = self.home();
        let out = Command::new(env!("CARGO_BIN_EXE_ommd"))
            .current_dir(self.path(""))
            .env("HOME", &home)
            .env("OMMD_MEMORY_DIR", &home)
            .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
            .env("OMMD_AUTH_TOKEN", "test-fake-token")
            .env("OMMD_MODEL", "moda")
            .env_remove("OMMD_API_KEY")
            .env_remove("MODA_API_KEY")
            .env_remove("OMMD_SETTINGS_FILE")
            .env_remove("OMMD_SETTING_SOURCES")
            .env_remove("OMMD_MANAGED_SETTINGS_FILE")
            .args(["-p", "go"])
            .args(extra)
            .stdin(Stdio::null())
            .output()
            .unwrap();
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(out.status.success() && String::from_utf8_lossy(&out.stdout).contains("D183-DONE"), "{stderr}");
        let requests = requests.lock().unwrap();
        let blocks = requests[1]["messages"].as_array().unwrap().iter().filter_map(|m| m["content"].as_array()).flatten();
        blocks.filter(|b| b["type"] == "tool_result").last().unwrap_or_else(|| panic!("no tool_result: {stderr}")).to_string()
    }
}

fn serve(call: Value, requests: Arc<Mutex<Vec<Value>>>) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let request = read_request(&mut stream);
            let (status, body) = if request["messages"].is_array() {
                let mut seen = requests.lock().unwrap();
                seen.push(request);
                let (block, stop) = match seen.len() {
                    1 => (call.clone(), "tool_use"),
                    _ => (json!({"type": "text", "text": "D183-DONE"}), "end_turn"),
                };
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
    let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
    let (mut buf, mut tmp) = (Vec::new(), [0u8; 8192]);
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
