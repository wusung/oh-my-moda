//! D-057: `ommd -p --permission-mode <mode>` must take effect (Claude Code
//! parity: `claude -p --permission-mode` applies the mode in print mode).
//!
//! A 127.0.0.1 stub Anthropic Messages API scripts one `write` tool call;
//! each test asserts the mode's observable behaviour. HOME and cwd are
//! tempdirs; the real `~/.ommd`, `~/.claude` and credentials are never touched.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use tempfile::TempDir;

const BIN: &str = env!("CARGO_BIN_EXE_ommd");
const CLASSIFIER_MARK: &str = "You are a permission classifier";

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

/// Read one HTTP request (headers + content-length body); returns the body.
fn read_request(stream: &mut std::net::TcpStream) -> String {
    let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(10)));
    let (mut buf, mut tmp) = (Vec::new(), [0u8; 8192]);
    loop {
        match stream.read(&mut tmp) {
            Ok(0) | Err(_) => break,
            Ok(n) => buf.extend_from_slice(&tmp[..n]),
        }
        let Some(pos) = find(&buf, b"\r\n\r\n") else { continue };
        let headers = String::from_utf8_lossy(&buf[..pos]).to_ascii_lowercase();
        let cl = headers
            .lines()
            .find_map(|l| l.strip_prefix("content-length:").and_then(|v| v.trim().parse::<usize>().ok()))
            .unwrap_or(0);
        if buf.len() >= pos + 4 + cl {
            return String::from_utf8_lossy(&buf[pos + 4..pos + 4 + cl]).to_string();
        }
    }
    String::new()
}

fn sse(events: Vec<serde_json::Value>) -> String {
    events
        .into_iter()
        .map(|ev| format!("event: {}\ndata: {}\n\n", ev["type"].as_str().unwrap_or("message"), ev))
        .collect()
}

/// (sse, json) bodies for one assistant turn with the given content blocks.
fn turn(content: serde_json::Value, stop: &str) -> (String, String) {
    let mut events = vec![serde_json::json!({"type":"message_start","message":{"id":"msg_mock","type":"message","role":"assistant","model":"mock-model","content":[],"stop_reason":null,"usage":{"input_tokens":5,"output_tokens":1}}})];
    for (i, block) in content.as_array().unwrap().iter().enumerate() {
        if block["type"] == "text" {
            events.push(serde_json::json!({"type":"content_block_start","index":i,"content_block":{"type":"text","text":""}}));
            events.push(serde_json::json!({"type":"content_block_delta","index":i,"delta":{"type":"text_delta","text":block["text"]}}));
        } else {
            events.push(serde_json::json!({"type":"content_block_start","index":i,"content_block":{"type":"tool_use","id":block["id"],"name":block["name"],"input":{}}}));
            events.push(serde_json::json!({"type":"content_block_delta","index":i,"delta":{"type":"input_json_delta","partial_json":block["input"].to_string()}}));
        }
        events.push(serde_json::json!({"type":"content_block_stop","index":i}));
    }
    events.push(serde_json::json!({"type":"message_delta","delta":{"stop_reason":stop,"stop_sequence":null},"usage":{"output_tokens":3}}));
    events.push(serde_json::json!({"type":"message_stop"}));
    let json = serde_json::json!({"id":"msg_mock","type":"message","role":"assistant","model":"mock-model","content":content,"stop_reason":stop,"stop_sequence":null,"usage":{"input_tokens":5,"output_tokens":3}});
    (sse(events), json.to_string())
}

/// Stub: classifier requests get `classifier_reply`; main-loop request #1 gets
/// a `write` tool call for `target`, later ones a final text turn.
fn start_stub(target: &Path, classifier_reply: &'static str) -> (u16, Arc<Mutex<Vec<String>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind stub");
    let port = listener.local_addr().unwrap().port();
    let requests = Arc::new(Mutex::new(Vec::new()));
    let reqs = Arc::clone(&requests);
    let write_call = serde_json::json!([{"type":"tool_use","id":"toolu_d057","name":"write","input":{"path":target.to_string_lossy(),"content":"d057"}}]);
    std::thread::spawn(move || {
        let mut main_turns = 0usize;
        for stream in listener.incoming().take(32) {
            let Ok(mut stream) = stream else { break };
            // D-060：ommd 先打 GET /v1/models 取模型上限；回 404（＝清單沒有上限），不佔腳本回覆
            let mut head = [0u8; 4];
            if matches!(stream.peek(&mut head), Ok(4)) && &head == b"GET " {
                let _ = read_request(&mut stream);
                let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\ncontent-type: application/json\r\ncontent-length: 2\r\nconnection: close\r\n\r\n{}");
                continue;
            }
            let body = read_request(&mut stream);
            let (sse_body, json_body) = if body.contains(CLASSIFIER_MARK) {
                turn(serde_json::json!([{"type":"text","text":classifier_reply}]), "end_turn")
            } else {
                main_turns += 1;
                if main_turns == 1 {
                    turn(write_call.clone(), "tool_use")
                } else {
                    turn(serde_json::json!([{"type":"text","text":"done"}]), "end_turn")
                }
            };
            let streaming = body.contains("\"stream\":true") || body.contains("\"stream\": true");
            reqs.lock().unwrap().push(body);
            let (ctype, out) = if streaming { ("text/event-stream", sse_body) } else { ("application/json", json_body) };
            let resp = format!("HTTP/1.1 200 OK\r\ncontent-type: {ctype}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{out}", out.len());
            let _ = stream.write_all(resp.as_bytes());
        }
    });
    (port, requests)
}

struct Outcome {
    code: i32,
    stderr: String,
    requests: Vec<String>,
    written: bool,
    _dirs: [TempDir; 4],
}

impl Outcome {
    /// The tool_result text the CLI sent back to the model (follow-up main-loop request).
    fn tool_result(&self) -> String {
        let mut found = String::new();
        for body in self.requests.iter().filter(|b| !b.contains(CLASSIFIER_MARK)) {
            let Ok(v) = serde_json::from_str::<serde_json::Value>(body) else { continue };
            for msg in v["messages"].as_array().into_iter().flatten() {
                for block in msg["content"].as_array().into_iter().flatten() {
                    if block["type"] == "tool_result" && block["tool_use_id"] == "toolu_d057" {
                        found = block["content"].as_str().map(str::to_string).unwrap_or_else(|| block["content"].to_string());
                    }
                }
            }
        }
        found
    }
    fn classifier_called(&self) -> bool {
        self.requests.iter().any(|b| b.contains(CLASSIFIER_MARK))
    }
}

/// 寫入目標在工作目錄內。
fn run_print(mode: Option<&str>, classifier_reply: &'static str) -> Outcome {
    run_print_to(mode, classifier_reply, false)
}

/// `outside`：寫入目標在工作目錄外。
fn run_print_to(mode: Option<&str>, classifier_reply: &'static str, outside: bool) -> Outcome {
    let home = tempfile::Builder::new().prefix("ommd-d057-home-").tempdir().unwrap();
    let memory = tempfile::Builder::new().prefix("ommd-d057-mem-").tempdir().unwrap();
    let proj = tempfile::Builder::new().prefix("ommd-d057-proj-").tempdir().unwrap();
    let proj_path: PathBuf = proj.path().canonicalize().unwrap();
    let other = tempfile::Builder::new().prefix("ommd-d057-other-").tempdir().unwrap();
    let target = if outside { other.path().canonicalize().unwrap() } else { proj_path.clone() }.join("out.txt");
    let (port, reqs) = start_stub(&target, classifier_reply);
    let mut cmd = Command::new(BIN);
    cmd.current_dir(&proj_path)
        .env("HOME", home.path())
        .env("OMMD_MEMORY_DIR", memory.path())
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_MODEL", "moda") // D-064：未設模型不送請求
        .env_remove("OMMD_API_KEY")
        .env_remove("MODA_API_KEY")
        .env_remove("OMMD_SETTINGS_FILE")
        .env_remove("OMMD_NONINTERACTIVE")
        .env_remove("CLAUDE_CODE_AUTO_MODE_MODEL")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .arg("-p")
        .arg("write the file");
    if let Some(m) = mode {
        cmd.arg("--permission-mode").arg(m);
    }
    let out = cmd.output().expect("spawn ommd");
    let requests = reqs.lock().unwrap().clone();
    Outcome {
        code: out.status.code().unwrap_or(-1),
        stderr: String::from_utf8_lossy(&out.stderr).to_string(),
        requests,
        written: target.exists(),
        _dirs: [home, memory, proj, other],
    }
}

#[test]
fn d057_print_without_mode_denies_write() {
    let o = run_print(None, "allow");
    assert_eq!(o.code, 0, "stderr: {}", o.stderr);
    assert!(!o.written, "-p default must not write; tool_result: {}", o.tool_result());
    assert!(!o.classifier_called(), "default mode must not consult the classifier");
    assert!(!o.tool_result().to_lowercase().contains("plan mode"), "{}", o.tool_result());
}

#[test]
fn d057_print_plan_mode_refuses_write() {
    let o = run_print(Some("plan"), "allow");
    assert_eq!(o.code, 0, "stderr: {}", o.stderr);
    assert!(!o.written, "plan mode must not write the file");
    let result = o.tool_result();
    assert!(result.to_lowercase().contains("plan mode"), "tool_result must cite plan mode: {result}");
    assert!(!o.classifier_called());
}

#[test]
fn d057_print_accept_edits_allows_write() {
    let o = run_print(Some("acceptEdits"), "deny");
    assert_eq!(o.code, 0, "stderr: {}", o.stderr);
    assert!(o.written, "acceptEdits must allow the edit; tool_result: {}", o.tool_result());
    assert!(!o.classifier_called(), "acceptEdits must not consult the classifier");
}

#[test]
fn d057_print_auto_mode_goes_through_classifier() {
    let o = run_print_to(Some("auto"), "deny", true);
    assert_eq!(o.code, 0, "stderr: {}", o.stderr);
    assert!(o.classifier_called(), "auto mode must consult the permission classifier");
    assert!(!o.written, "classifier said deny; file must not be written");
    let result = o.tool_result();
    assert!(result.contains("permission denied by classifier"), "tool_result: {result}");
}

/// auto 模式在工作目錄內的檔案編輯直接執行，不送分類器；目錄外才送（D-133）。
#[test]
fn d057_print_auto_mode_writes_inside_without_classifier() {
    let inside = run_print(Some("auto"), "deny");
    assert_eq!(inside.code, 0, "stderr: {}", inside.stderr);
    assert!(inside.written, "tool_result: {}", inside.tool_result());
    assert!(!inside.classifier_called());

    let outside = run_print_to(Some("auto"), "allow", true);
    assert!(outside.classifier_called(), "目錄外的寫入應送分類器");
    assert!(outside.written, "分類器允許後應寫入；tool_result: {}", outside.tool_result());
}
