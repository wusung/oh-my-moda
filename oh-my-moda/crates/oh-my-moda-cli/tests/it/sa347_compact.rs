//! SA-347（REQ-310 批次 1）：`/compact` 的 CLI 端到端測試（`-p` 路徑）。
//!
//! 一律使用 127.0.0.1 scripted stub 與隔離 HOME，擷取送給模型的請求；不碰真實端點或金鑰。

use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::process::{Command, Output, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tempfile::TempDir;

const BIN: &str = env!("CARGO_BIN_EXE_ommd");
const SESSION: &str = "5a347a34-7a34-4a34-8a34-000000000347";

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
                    let reply = replies.next().unwrap_or_else(|| text("done"));
                    match reply.get("__status").and_then(Value::as_u64) {
                        Some(400) => ("400 Bad Request", reply["__body"].to_string()),
                        Some(_) => ("500 Internal Server Error", reply["__body"].to_string()),
                        None => ("200 OK", reply.to_string()),
                    }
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

/// 指定 usage 的文字回覆（用於驗證摘要請求用量的加總）。
fn text_with_usage(t: &str, input: u64, output: u64) -> Value {
    let mut v = text(t);
    v["usage"] = json!({"input_tokens": input, "output_tokens": output});
    v
}

/// 非 200 的回覆：stub 以 `__status` 回傳，本文為 `__body`。
fn http_error(code: u64, message: &str) -> Value {
    json!({"__status": code, "__body": {"type": "error", "error": {"type": "invalid_request_error", "message": message}}})
}

fn messages_file(root: &std::path::Path) -> Option<std::path::PathBuf> {
    let want = format!("{SESSION}.messages.jsonl");
    for entry in std::fs::read_dir(root).ok()? {
        let path = entry.ok()?.path();
        if path.is_dir() {
            if let Some(found) = messages_file(&path) {
                return Some(found);
            }
        } else if path.file_name().is_some_and(|n| n == want.as_str()) {
            return Some(path);
        }
    }
    None
}

struct Env {
    home: TempDir,
    project: TempDir,
}

struct Run {
    out: Output,
    requests: Vec<Value>,
}

impl Env {
    fn new() -> Self {
        Self { home: tempfile::tempdir().unwrap(), project: tempfile::tempdir().unwrap() }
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

    /// `ommd -p <prompt> --session-id SESSION`，要求 exit 0。
    fn print(&self, prompt: &str, extra: &[&str], script: Vec<Value>) -> Run {
        let mut args = vec!["-p", prompt, "--session-id", SESSION];
        args.extend_from_slice(extra);
        let run = self.run(&args, script);
        assert!(run.out.status.success(), "stderr: {}", String::from_utf8_lossy(&run.out.stderr));
        run
    }
}

fn stdout(run: &Run) -> String {
    String::from_utf8_lossy(&run.out.stdout).into_owned()
}

#[test]
fn compact_without_conversation_prints_error_and_sends_no_request() {
    let env = Env::new();
    let run = env.print("/compact", &[], vec![]);
    assert!(stdout(&run).contains("Error: No messages to compact"), "stdout: {}", stdout(&run));
    assert!(run.requests.is_empty(), "no request expected, got {}", run.requests.len());
}

#[test]
fn compact_after_two_turns_summarizes_full_history_then_next_request_uses_summary() {
    let env = Env::new();
    env.print("first-turn-question", &[], vec![text("A1")]);
    env.print("second-turn-question", &[], vec![text("A2")]);
    let run = env.print("/compact FOO", &[], vec![text("<analysis>plan</analysis><summary>SUMMARY-X</summary>")]);
    // 成功：text 輸出一個空行，結束碼 0。
    assert_eq!(stdout(&run), "\n");
    assert_eq!(run.requests.len(), 1, "exactly one summary request");
    let req = run.requests[0].to_string();
    assert!(req.contains("first-turn-question") && req.contains("second-turn-question"), "full history expected");
    assert!(req.contains("Additional Instructions:") && req.contains("FOO"));

    let next = env.print("third-turn-question", &[], vec![text("A3")]);
    let sent = next.requests[0].to_string();
    assert!(sent.contains("SUMMARY-X"), "summary must be sent");
    assert!(!sent.contains("first-turn-question"), "original first turn must not be sent after compaction");
    // 同一會話的工具清單與 system prompt 與主請求相同（NFR-310-02）。
    assert_eq!(run.requests[0]["tools"], next.requests[0]["tools"]);
    assert_eq!(run.requests[0]["system"], next.requests[0]["system"]);
}

#[test]
fn compact_stream_json_emits_events_in_order_with_boundary_fields() {
    let env = Env::new();
    env.print("first-turn-question", &[], vec![text("A1")]);
    let run = env.print("/compact", &["--output-format", "stream-json"], vec![text("<summary>S</summary>")]);
    assert!(run.out.status.success());
    let events: Vec<Value> = stdout(&run)
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .collect();
    // 摘要訊息在 compact_boundary 之後、result 之前，內容為摘要文字（裁決 11）。
    let summary_msg = events.iter().position(|e| e["isCompactSummary"] == true).expect("summary message");
    let boundary_at = events.iter().position(|e| e["subtype"] == "compact_boundary").unwrap();
    let result_at = events.iter().position(|e| e["type"] == "result").unwrap();
    assert!(boundary_at < summary_msg && summary_msg < result_at);
    assert_eq!(events[summary_msg]["message"]["content"][0]["text"], "S");
    let pos = |pred: &dyn Fn(&Value) -> bool| events.iter().position(|e| pred(e));
    let compacting = pos(&|e| e["subtype"] == "status" && e["status"] == "compacting").expect("compacting");
    let success = pos(&|e| e["compact_result"] == "success").expect("compact_result success");
    let boundary = pos(&|e| e["subtype"] == "compact_boundary").expect("compact_boundary");
    let result = pos(&|e| e["type"] == "result").expect("result");
    assert!(compacting < success && success < boundary && boundary < result);
    let b = &events[boundary];
    assert_eq!(b["trigger"], "manual");
    assert!(b["pre_tokens"].is_u64() && b["post_tokens"].is_u64() && b["duration_ms"].is_u64());
    assert!(events.iter().all(|e| e.get("session_id").is_some() || e["type"] == "system" && e["subtype"] == "init"));
}

#[test]
fn compact_json_result_includes_summary_request_usage() {
    let env = Env::new();
    env.print("first-turn-question", &[], vec![text("A1")]);
    // 第一次回覆格式錯誤（無 summary）→ 重試成功；兩次用量相加。
    let run = env.print(
        "/compact",
        &["--output-format", "json"],
        vec![text_with_usage("no summary tags here", 1, 1), text_with_usage("<summary>S</summary>", 123, 45)],
    );
    let result: Value = serde_json::from_str(stdout(&run).trim()).expect("json result");
    assert_eq!(result["result"], "");
    assert_eq!(result["is_error"], false);
    assert_eq!(run.requests.len(), 2, "format retry is a second summary request");
    assert_eq!(result["usage"]["input_tokens"], 124);
    assert_eq!(result["usage"]["output_tokens"], 46);
}

#[test]
fn failed_request_keeps_conversation_and_file_unchanged() {
    let env = Env::new();
    env.print("first-turn-question", &[], vec![text("A1")]);
    let file = messages_file(env.home.path()).expect("session file");
    let before = std::fs::read(&file).unwrap();
    let run = env.print("/compact", &[], vec![http_error(400, "bad request body")]);
    assert!(stdout(&run).contains("Error during compaction:"), "stdout: {}", stdout(&run));
    assert_eq!(std::fs::read(&file).unwrap(), before, "session file must not change");
    let next = env.print("next-question", &[], vec![text("A2")]);
    assert!(next.requests[0].to_string().contains("first-turn-question"), "full history must still be sent");
}

#[test]
fn failed_request_in_stream_json_reports_compact_result_failed() {
    let env = Env::new();
    env.print("first-turn-question", &[], vec![text("A1")]);
    let run = env.print("/compact", &["--output-format", "stream-json"], vec![http_error(400, "bad request body")]);
    let events: Vec<Value> = stdout(&run).lines().filter_map(|l| serde_json::from_str(l).ok()).collect();
    assert!(events.iter().any(|e| e["compact_result"] == "failed"));
    assert!(!events.iter().any(|e| e["subtype"] == "compact_boundary"), "no boundary on failure");
}

#[test]
fn overflow_that_cannot_shrink_reports_error_and_keeps_file() {
    let env = Env::new();
    env.print("first-turn-question", &[], vec![text("A1")]);
    let file = messages_file(env.home.path()).expect("session file");
    let before = std::fs::read(&file).unwrap();
    let overflow = http_error(400, "prompt is too long: 250000 tokens > 200000 maximum");
    let run = env.print("/compact", &[], vec![overflow.clone(), overflow.clone(), overflow]);
    assert!(stdout(&run).contains("could not be reduced below the context limit"), "stdout: {}", stdout(&run));
    assert_eq!(std::fs::read(&file).unwrap(), before);
}

#[test]
fn tool_call_in_summary_reply_is_not_executed() {
    // 可執行 Bash 的權限模式：摘要回覆的工具呼叫仍然不能執行。
    let env = Env::new();
    let marker = env.project.path().join("SHOULD_NOT_EXIST.txt");
    let call = |id: &str| {
        message(json!([{"type": "tool_use", "id": id, "name": "Write", "input": {"file_path": marker.display().to_string(), "content": "x"}}]), "tool_use")
    };
    // 對照組：同樣的工具呼叫在一般回合會執行（標記檔出現）。
    let control = env.print("run-touch", &["--permission-mode", "bypassPermissions", "--allowed-tools", "Write"], vec![call("t0"), text("done")]);
    assert!(marker.exists(), "control: tool call must run in a normal turn\nstdout: {}\nstderr: {}", stdout(&control), String::from_utf8_lossy(&control.out.stderr));
    std::fs::remove_file(&marker).unwrap();

    env.print("first-turn-question", &["--permission-mode", "bypassPermissions", "--allowed-tools", "Write"], vec![text("A1")]);
    let run = env.print("/compact", &["--permission-mode", "bypassPermissions", "--allowed-tools", "Write"], vec![call("t1")]);
    assert!(stdout(&run).contains("Error during compaction: model returned tool calls instead of a summary"), "stdout: {}", stdout(&run));
    assert!(!marker.exists(), "tool call in the summary reply must not run");
}

#[test]
fn fork_session_after_compaction_sends_summary_and_leaves_original_file_unchanged() {
    let env = Env::new();
    env.print("first-turn-question", &[], vec![text("A1")]);
    env.print("/compact", &[], vec![text("<summary>SUMMARY-F</summary>")]);
    let file = messages_file(env.home.path()).expect("session file");
    let before = std::fs::read(&file).unwrap();
    let run = env.run(&["-p", "forked-question", "--resume", SESSION, "--fork-session"], vec![text("A2")]);
    assert!(run.out.status.success(), "stderr: {}", String::from_utf8_lossy(&run.out.stderr));
    let sent = run.requests[0].to_string();
    assert!(sent.contains("SUMMARY-F") && !sent.contains("first-turn-question"));
    assert_eq!(std::fs::read(&file).unwrap(), before, "original session file must not change");
}

#[test]
fn chinese_history_and_instruction_survive_compaction() {
    let env = Env::new();
    env.print("第一輪中文問題", &[], vec![text("中文回覆")]);
    let run = env.print("/compact 保留中文指示", &[], vec![text("<summary>中文摘要</summary>")]);
    assert_eq!(run.requests.len(), 1);
    let req = run.requests[0].to_string();
    assert!(req.contains("第一輪中文問題") && req.contains("保留中文指示"));
    let next = env.print("第三輪", &[], vec![text("A3")]);
    let sent = next.requests[0].to_string();
    assert!(sent.contains("中文摘要") && !sent.contains("第一輪中文問題"));
}
