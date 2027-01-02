//! D-396／REQ-291 AC-291-16b：不同外掛的同名技能 `dup` 都可用（`alpha:dup`、`beta:dup`）。
//!
//! 用已安裝外掛（`~/.ommd/plugins/registry.json`，alpha 先 beta 後）載入兩個各含技能
//! `dup` 的外掛，再以 127.0.0.1 scripted stub 擷取送給模型的 `Skill` 工具行為；不碰真實
//! 端點或金鑰。隔離 HOME。

use serde_json::{json, Value};
use std::fs;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tempfile::TempDir;

const BIN: &str = env!("CARGO_BIN_EXE_ommd");

/// 讀完一個 HTTP 請求；GET（模型清單）回 `None`。
fn read_body(stream: &mut std::net::TcpStream) -> Option<Value> {
    let mut buf = Vec::new();
    let mut tmp = [0u8; 8192];
    while let Ok(n) = stream.read(&mut tmp) {
        if n == 0 {
            break;
        }
        buf.extend_from_slice(&tmp[..n]);
        let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") else { continue };
        if buf.starts_with(b"GET ") {
            return None;
        }
        let head = String::from_utf8_lossy(&buf[..pos]).to_ascii_lowercase();
        let len: usize = head
            .lines()
            .find_map(|l| l.strip_prefix("content-length:"))
            .and_then(|v| v.trim().parse().ok())
            .unwrap_or(0);
        if buf.len() >= pos + 4 + len {
            return serde_json::from_slice(&buf[pos + 4..]).ok();
        }
    }
    None
}

/// 依序回覆 `script`（用完後一律回 `done`），記錄每個請求本文。
fn start_stub(script: Vec<Value>) -> (u16, Arc<Mutex<Vec<Value>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind stub");
    let port = listener.local_addr().unwrap().port();
    let requests = Arc::new(Mutex::new(Vec::new()));
    let sink = Arc::clone(&requests);
    std::thread::spawn(move || {
        let mut replies = script.into_iter();
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { break };
            let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
            let (status, body) = match read_body(&mut stream) {
                None => ("404 Not Found", "{}".to_string()),
                Some(request) => {
                    sink.lock().unwrap().push(request);
                    ("200 OK", replies.next().unwrap_or_else(|| text("done")).to_string())
                }
            };
            let _ = stream.write_all(
                format!(
                    "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                    body.len()
                )
                .as_bytes(),
            );
        }
    });
    (port, requests)
}

fn message(content: Value, stop: &str) -> Value {
    json!({"id": "msg", "type": "message", "role": "assistant", "model": "stub", "content": content,
        "stop_reason": stop, "usage": {"input_tokens": 1, "output_tokens": 1}})
}

fn text(t: &str) -> Value {
    message(json!([{"type": "text", "text": t}]), "end_turn")
}

/// 一則回應內的多個工具呼叫；id 依序為 `<prefix>0`、`<prefix>1`…
fn calls(prefix: &str, calls: &[(&str, Value)]) -> Value {
    let blocks: Vec<Value> = calls
        .iter()
        .enumerate()
        .map(|(i, (name, input))| json!({"type": "tool_use", "id": format!("{prefix}{i}"), "name": name, "input": input}))
        .collect();
    message(json!(blocks), "tool_use")
}

fn skill(id: &str, name: &str, args: &str) -> Value {
    let input = if args.is_empty() { json!({"skill": name}) } else { json!({"skill": name, "args": args}) };
    calls(id, &[("Skill", input)])
}

/// 隔離的 HOME 與專案目錄。
struct Env {
    home: TempDir,
    project: TempDir,
}

struct Run {
    out: std::process::Output,
    requests: Vec<Value>,
}

impl Env {
    fn new() -> Self {
        Self { home: tempfile::tempdir().unwrap(), project: tempfile::tempdir().unwrap() }
    }

    /// 外掛 `name`（一個技能目錄 `skill`），回傳外掛根目錄。
    fn plugin(&self, name: &str, skill: &str, content: &str) -> String {
        let root = self.home.path().join("plugins").join(name);
        write(&root.join(skill).join("SKILL.md"), content);
        root.to_string_lossy().into_owned()
    }

    /// 寫入 registry，註冊兩個已啟用外掛（依序 alpha、beta）。
    fn write_registry(&self, alpha: &str, beta: &str) {
        let dir = self.home.path().join(".ommd").join("plugins");
        fs::create_dir_all(&dir).unwrap();
        let reg = json!({
            "plugins": [
                {"name": "alpha", "version": "", "enabled": true, "source": "default", "installed_at": "0", "path": alpha},
                {"name": "beta", "version": "", "enabled": true, "source": "default", "installed_at": "0", "path": beta},
            ]
        });
        fs::write(dir.join("registry.json"), reg.to_string()).unwrap();
    }

    fn run(&self, args: &[&str], script: Vec<Value>) -> Run {
        let (port, requests) = start_stub(script);
        let out = Command::new(BIN)
            .args(args)
            .env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("HOME", self.home.path())
            .env("OMMD_MEMORY_DIR", self.home.path().join("memory"))
            .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
            .env("OMMD_AUTH_TOKEN", "test-fake-token")
            .env("OMMD_TRUST_WORKSPACE", "1")
            .env("OMMD_MODEL", "moda")
            .current_dir(self.project.path())
            .stdin(Stdio::null())
            .output()
            .expect("spawn ommd");
        let requests = requests.lock().unwrap().clone();
        Run { out, requests }
    }

    /// `ommd -p go`，模型依 `script` 回覆；要求 exit 0。
    fn print(&self, extra: &[&str], script: Vec<Value>) -> Run {
        let run = self.run(&[&["-p", "go"], extra].concat(), script);
        assert!(run.out.status.success(), "stderr: {}", String::from_utf8_lossy(&run.out.stderr));
        run
    }

    /// 呼叫一次 `Skill`，回傳 (tool_result 文字, is_error, 後續 user 文字)。
    fn call(&self, extra: &[&str], name: &str, args: &str) -> (String, bool, Vec<String>) {
        let run = self.print(extra, vec![skill("t", name, args)]);
        let (content, is_error) = run.result("t0");
        (content, is_error, run.follow_ups(1))
    }
}

fn write(path: &Path, content: &str) -> PathBuf {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, content).unwrap();
    path.parent().unwrap().canonicalize().unwrap()
}

impl Run {
    fn tools(&self, request: usize) -> Vec<String> {
        self.requests[request]["tools"]
            .as_array()
            .map(|a| a.iter().filter_map(|t| t["name"].as_str().map(str::to_string)).collect())
            .unwrap_or_default()
    }

    /// 最後一個請求中，指定 tool_use 的結果。
    fn result(&self, id: &str) -> (String, bool) {
        let messages = self.requests.last().unwrap()["messages"].as_array().unwrap();
        let block = messages
            .iter()
            .flat_map(|m| m["content"].as_array().into_iter().flatten())
            .find(|b| b["type"] == "tool_result" && b["tool_use_id"] == id)
            .unwrap_or_else(|| panic!("no tool_result {id}: {messages:?}"));
        (block["content"].as_str().unwrap().to_string(), block["is_error"].as_bool().unwrap_or(false))
    }

    /// 第 `request` 個請求最後一則 user 訊息中，tool_result 之後的文字。
    fn follow_ups(&self, request: usize) -> Vec<String> {
        let messages = self.requests[request]["messages"].as_array().unwrap();
        for (i, m) in messages.iter().enumerate() {
            assert_eq!(m["role"], if i % 2 == 0 { "user" } else { "assistant" }, "roles must alternate: {messages:?}");
        }
        let blocks = messages.last().unwrap()["content"].as_array().unwrap();
        let first_text = blocks.iter().position(|b| b["type"] == "text").unwrap_or(blocks.len());
        assert!(blocks[first_text..].iter().all(|b| b["type"] == "text"), "tool_result after text: {blocks:?}");
        blocks[first_text..].iter().map(|b| b["text"].as_str().unwrap().to_string()).collect()
    }
}

const ALPHA: &str = "---\nname: dup\ndescription: alpha skill\n---\nBODY-ALPHA\n";
const BETA: &str = "---\nname: dup\ndescription: beta skill\n---\nBODY-BETA\n";

// ---------- AC-291-16b：兩個外掛同名技能都列在清單，各自可載入 ----------

#[test]
fn ac_291_16b_two_plugins_same_skill_both_available() {
    let env = Env::new();
    let alpha = env.plugin("alpha", "dup", ALPHA);
    let beta = env.plugin("beta", "dup", BETA);
    env.write_registry(&alpha, &beta);

    // Skill 工具載入 alpha:dup 與 beta:dup 各自內容。
    let (content, _, follow) = env.call(&[], "alpha:dup", "");
    assert_eq!(content, "Launching skill: alpha:dup");
    assert!(follow[0].ends_with("BODY-ALPHA"), "{follow:?}");
    let (content, _, follow) = env.call(&[], "beta:dup", "");
    assert_eq!(content, "Launching skill: beta:dup");
    assert!(follow[0].ends_with("BODY-BETA"), "{follow:?}");

    // 清單兩筆 `alpha:dup`、`beta:dup`。
    let run = env.print(&[], vec![]);
    assert!(run.tools(0).contains(&"Skill".to_string()));
    let sent = json!(run.requests).to_string();
    assert!(sent.contains("alpha:dup") && sent.contains("beta:dup"), "{sent}");
}

// ---------- AC-291-16b：裸名 `dup` 對 Skill 工具回報歧義 ----------

#[test]
fn ac_291_16b_bare_name_is_ambiguous() {
    let env = Env::new();
    let alpha = env.plugin("alpha", "dup", ALPHA);
    let beta = env.plugin("beta", "dup", BETA);
    env.write_registry(&alpha, &beta);

    let (content, is_error, _) = env.call(&[], "dup", "");
    assert_eq!(
        content,
        "Unknown skill: dup. Several skills match that name: alpha:dup, beta:dup — invoke one by its full name."
    );
    assert!(is_error);
}
