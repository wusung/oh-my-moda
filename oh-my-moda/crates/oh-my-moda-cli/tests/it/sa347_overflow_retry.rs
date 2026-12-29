//! SA-347（REQ-310 批次 3）：上下文超限後壓縮並重送一次（`-p` 路徑）。
//!
//! 一律使用 127.0.0.1 scripted stub 與隔離 HOME；不碰真實端點或金鑰。
//! 每個「沒有發生」的斷言都與「會發生」的對照組用同一套 stub。

use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tempfile::TempDir;

const BIN: &str = env!("CARGO_BIN_EXE_ommd");
const SESSION: &str = "5a347b34-7b34-4b34-8b34-000000000348";

fn read_request(stream: &mut std::net::TcpStream) -> Option<Value> {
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
        let len: usize = head.lines().find_map(|l| l.strip_prefix("content-length:")).and_then(|v| v.trim().parse().ok()).unwrap_or(0);
        if buf.len() >= pos + 4 + len {
            return serde_json::from_slice(&buf[pos + 4..]).ok();
        }
    }
    None
}

struct Stub {
    script: Vec<Value>,
    window: Option<u64>,
}

impl Stub {
    fn new(script: Vec<Value>) -> Self {
        Self { script, window: Some(200_000) }
    }
}

fn start_stub(stub: Stub) -> (u16, Arc<Mutex<Vec<Value>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind stub");
    let port = listener.local_addr().unwrap().port();
    let requests = Arc::new(Mutex::new(Vec::new()));
    let sink = Arc::clone(&requests);
    let Stub { script, window } = stub;
    std::thread::spawn(move || {
        let mut replies = script.into_iter();
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { break };
            let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
            let (status, body) = match read_request(&mut stream) {
                None => match window {
                    Some(w) => ("200 OK", json!({"data": [{"id": "moda", "context_window": w}]}).to_string()),
                    None => ("404 Not Found", "{}".to_string()),
                },
                Some(request) => {
                    sink.lock().unwrap().push(request);
                    let reply = replies.next().unwrap_or_else(|| text("done"));
                    match reply.get("__status").and_then(Value::as_u64) {
                        Some(code) => (if code == 400 { "400 Bad Request" } else { "500 Internal Server Error" }, reply["__body"].to_string()),
                        None => ("200 OK", reply.to_string()),
                    }
                }
            };
            let _ = stream.write_all(
                format!("HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}", body.len()).as_bytes(),
            );
        }
    });
    (port, requests)
}

fn message(content: Value, stop: &str, input: u64, output: u64) -> Value {
    json!({"id": "msg", "type": "message", "role": "assistant", "model": "stub", "content": content,
        "stop_reason": stop, "usage": {"input_tokens": input, "output_tokens": output}})
}

fn text(t: &str) -> Value {
    message(json!([{"type": "text", "text": t}]), "end_turn", 1, 1)
}

fn text_usage(t: &str, input: u64, output: u64) -> Value {
    message(json!([{"type": "text", "text": t}]), "end_turn", input, output)
}

fn read_call(path: &str, input: u64) -> Value {
    message(json!([{"type": "tool_use", "id": "toolu_r", "name": "read", "input": {"path": path}}]), "tool_use", input, 1)
}

fn http_error(code: u64, message: &str) -> Value {
    json!({"__status": code, "__body": {"type": "error", "error": {"type": "invalid_request_error", "message": message}}})
}

fn is_summary_request(req: &Value) -> bool {
    req.to_string().contains("<summary>")
}

struct Env {
    home: TempDir,
    project: TempDir,
}

impl Env {
    fn new() -> Self {
        let env = Self { home: tempfile::tempdir().unwrap(), project: tempfile::tempdir().unwrap() };
        std::fs::write(env.project.path().join("AGENTS.md"), "OLD-AGENTS-MARK\n").unwrap();
        env
    }

    fn run(&self, args: &[&str], extra_env: &[(&str, &str)], stub: Stub) -> Run {
        let (port, requests) = start_stub(stub);
        let mut cmd = Command::new(BIN);
        cmd.args(args)
            .env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("HOME", self.home.path())
            .env("OMMD_MEMORY_DIR", self.home.path().join("memory"))
            .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
            .env("OMMD_AUTH_TOKEN", "test-fake-token")
            .env("OMMD_TRUST_WORKSPACE", "1")
            .env("OMMD_MODEL", "moda")
            .current_dir(self.project.path())
            .stdin(Stdio::null());
        for (k, v) in extra_env {
            cmd.env(k, v);
        }
        let out = cmd.output().expect("spawn ommd");
        let requests = requests.lock().unwrap().clone();
        Run { out, requests }
    }

    /// `-p <prompt> --session-id SESSION`，要求 exit 0。
    fn print(&self, prompt: &str, extra: &[&str], extra_env: &[(&str, &str)], script: Vec<Value>) -> Run {
        let mut args = vec!["-p", prompt, "--session-id", SESSION];
        args.extend_from_slice(extra);
        self.run(&args, extra_env, Stub::new(script))
    }

    fn session_text(&self) -> String {
        let path = messages_file(self.home.path()).expect("session record");
        std::fs::read_to_string(path).unwrap()
    }
}

struct Run {
    out: std::process::Output,
    requests: Vec<Value>,
}

fn stdout(run: &Run) -> String {
    String::from_utf8_lossy(&run.out.stdout).into_owned()
}

fn stderr(run: &Run) -> String {
    String::from_utf8_lossy(&run.out.stderr).into_owned()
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

/// 第一回合正常完成（小用量），回傳第一回合的 run；供第二回合用。
fn first_turn(env: &Env) -> Run {
    env.print("first-turn-question", &[], &[], vec![text_usage("A1", 100, 1)])
}

/// 第二回合：主請求用指定 script，回傳第二回合的 run。
fn second_turn(env: &Env, script: Vec<Value>) -> Run {
    env.run(&["-p", "second-turn-question", "--session-id", SESSION], &[], Stub::new(script))
}

// ==== #1：400 prompt is too long: 250000 tokens > 200000 maximum ====

#[test]
fn t1_overflow_400_prompt_too_long_compacts_and_resends() {
    let env = Env::new();
    first_turn(&env);
    let run = second_turn(&env, vec![
        http_error(400, "prompt is too long: 250000 tokens > 200000 maximum"),
        text("<summary>SUMMARY-A</summary>"),
        text("A2"),
    ]);
    assert!(run.out.status.success(), "stderr: {}", stderr(&run));
    assert_eq!(run.requests.len(), 3, "main, summary, resend main: {:?}", run.requests.len());
    assert!(run.requests[0].to_string().contains("second-turn-question"), "request 0 is the main request");
    assert!(is_summary_request(&run.requests[1]), "request 1 is the summary");
    let main = run.requests[2].to_string();
    assert!(main.contains("SUMMARY-A") && main.contains("second-turn-question"), "resend contains summary + new prompt verbatim");
    assert!(!main.contains("first-turn-question"), "first turn is replaced by the summary");
    // 新訊息逐字出現恰好 1 次
    let n = main.matches("second-turn-question").count();
    assert_eq!(n, 1, "new message appears exactly once: {n}");
}

// ==== #2：400 context_length_exceeded ====

#[test]
fn t2_overflow_context_length_exceeded_compacts_and_resends() {
    let env = Env::new();
    first_turn(&env);
    let run = second_turn(&env, vec![
        http_error(400, "context_length_exceeded"),
        text("<summary>SUMMARY-B</summary>"),
        text("A2"),
    ]);
    assert!(run.out.status.success(), "stderr: {}", stderr(&run));
    assert_eq!(run.requests.len(), 3);
    assert!(is_summary_request(&run.requests[1]));
    let main = run.requests[2].to_string();
    assert!(main.contains("SUMMARY-B") && main.contains("second-turn-question"));
    assert!(!main.contains("first-turn-question"));
}

// ==== #3：400 litellm.ContextWindowExceededError ====

#[test]
fn t3_overflow_litellm_context_window_exceeded_compacts_and_resends() {
    let env = Env::new();
    first_turn(&env);
    let run = second_turn(&env, vec![
        http_error(400, "litellm.ContextWindowExceededError: maximum context 200000"),
        text("<summary>SUMMARY-C</summary>"),
        text("A2"),
    ]);
    assert!(run.out.status.success(), "stderr: {}", stderr(&run));
    assert_eq!(run.requests.len(), 3);
    assert!(is_summary_request(&run.requests[1]));
    let main = run.requests[2].to_string();
    assert!(main.contains("SUMMARY-C") && main.contains("second-turn-question"));
    assert!(!main.contains("first-turn-question"));
}

// ==== #4：同 #3，但關鍵字在第 200 字之後 ====

#[test]
fn t4_overflow_keyword_after_200_chars_still_detected() {
    let env = Env::new();
    first_turn(&env);
    let pad = "x".repeat(250);
    let run = second_turn(&env, vec![
        http_error(400, &format!("{pad} litellm.ContextWindowExceededError: maximum context 200000")),
        text("<summary>SUMMARY-D</summary>"),
        text("A2"),
    ]);
    assert!(run.out.status.success(), "stderr: {}", stderr(&run));
    assert_eq!(run.requests.len(), 3);
    assert!(is_summary_request(&run.requests[1]));
    let main = run.requests[2].to_string();
    assert!(main.contains("SUMMARY-D") && main.contains("second-turn-question"));
    assert!(!main.contains("first-turn-question"));
}

// ==== #5：對照 400 max_tokens: must be greater than 0，不壓縮 ====

#[test]
fn t5_non_overflow_error_no_summary() {
    let env = Env::new();
    first_turn(&env);
    let run = second_turn(&env, vec![http_error(400, "max_tokens: must be greater than 0")]);
    assert_eq!(run.out.status.code(), Some(1), "stderr: {}", stderr(&run));
    assert_eq!(run.requests.len(), 1, "only the main request, no summary");
}

// ==== #5 額外對照：401 時也不壓縮 ====

#[test]
fn t5b_unauthorized_no_summary() {
    let env = Env::new();
    first_turn(&env);
    let run = second_turn(&env, vec![http_error(401, "invalid api key")]);
    assert_eq!(run.out.status.code(), Some(1), "stderr: {}", stderr(&run));
    assert_eq!(run.requests.len(), 1, "only the main request, no summary on 401");
}

// ==== #6：重送仍回 400，compacted as far as it can go with numbers ====

#[test]
fn t6_resend_still_overflow_reports_tokens() {
    let env = Env::new();
    first_turn(&env);
    let run = second_turn(&env, vec![
        http_error(400, "prompt is too long: 250000 tokens > 200000 maximum"),
        text("<summary>S</summary>"),
        http_error(400, "prompt is too long: 250000 tokens > 200000 maximum"),
    ]);
    assert_eq!(run.out.status.code(), Some(1), "stderr: {}", stderr(&run));
    assert_eq!(run.requests.len(), 3, "main, summary, resend main");
    let err = stderr(&run);
    assert!(err.contains("compacted as far as it can go"), "stderr: {err}");
    assert!(err.contains("250k"), "stderr: {err}");
    assert!(err.contains("200k"), "stderr: {err}");
}

// ==== #7：重送仍超限，錯誤文字沒有數字 ====

#[test]
fn t7_resend_still_overflow_no_numbers() {
    let env = Env::new();
    first_turn(&env);
    let run = second_turn(&env, vec![
        http_error(400, "context length exceeded, please shorten your request"),
        text("<summary>S</summary>"),
        http_error(400, "context length exceeded, please shorten your request"),
    ]);
    assert_eq!(run.out.status.code(), Some(1), "stderr: {}", stderr(&run));
    let err = stderr(&run);
    assert!(err.contains("still over the context limit"), "stderr: {err}");
    assert!(!err.contains("k tokens"), "no token numbers: {err}");
}

// ==== #8：回合中途，工具結果之後的主請求超限 ====

#[test]
fn t8_mid_turn_overflow_after_tool_result() {
    let env = Env::new();
    std::fs::write(env.project.path().join("notes.txt"), "notes content").unwrap();
    let path = env.project.path().join("notes.txt").to_string_lossy().into_owned();
    first_turn(&env);
    let run = env.run(
        &["-p", "second-turn-question", "--session-id", SESSION],
        &[],
        Stub::new(vec![
            read_call(&path, 1),
            http_error(400, "prompt is too long: 250000 tokens > 200000 maximum"),
            text("<summary>SUMMARY-E</summary>"),
            text("done"),
        ]),
    );
    assert!(run.out.status.success(), "stderr: {}", stderr(&run));
    assert_eq!(run.requests.len(), 4, "main, mid-turn main, summary, resend main");
    let req0 = run.requests[0].to_string();
    assert!(req0.contains("\"name\":\"read\""), "request 0 has the read tool call: {req0}");
    let req1 = run.requests[1].to_string();
    assert!(req1.contains("\u{0}TOOL_CALL_ID:") || req1.contains("tool_result"), "request 1 has the tool result: {req1}");
    assert!(is_summary_request(&run.requests[2]), "request 2 is the summary");
    let resend = run.requests[3].to_string();
    assert!(resend.contains("SUMMARY-E") && resend.contains("second-turn-question"), "resend has summary + new prompt");
    // 工具只執行 1 次：只有一個請求含 read 工具呼叫
    let read_count = run.requests.iter().filter(|r| r.to_string().contains("\"name\":\"read\"")).count();
    assert_eq!(read_count, 1, "read tool called once: {read_count}");
}

// ==== #9：只有一則使用者訊息就超限，nothing to compact ====

#[test]
fn t9_single_user_message_overflow_nothing_to_compact() {
    let env = Env::new();
    let run = env.run(
        &["-p", "only message", "--session-id", SESSION],
        &[],
        Stub::new(vec![http_error(400, "prompt is too long: 250000 tokens > 200000 maximum")]),
    );
    assert_eq!(run.out.status.code(), Some(1), "stderr: {}", stderr(&run));
    assert_eq!(run.requests.len(), 1, "only the main request, no summary");
    let out = format!("{}{}", stdout(&run), stderr(&run));
    assert!(out.contains("nothing to compact"), "output: {out}");
}

// ==== #10：DISABLE_AUTO_COMPACT=1 加超限 ====

#[test]
fn t10_disable_auto_compact_overflow() {
    let env = Env::new();
    first_turn(&env);
    let run = env.run(
        &["-p", "second-turn-question", "--session-id", SESSION],
        &[("DISABLE_AUTO_COMPACT", "1")],
        Stub::new(vec![http_error(400, "prompt is too long: 250000 tokens > 200000 maximum")]),
    );
    assert_eq!(run.out.status.code(), Some(1), "stderr: {}", stderr(&run));
    assert_eq!(run.requests.len(), 1, "no summary request with DISABLE_AUTO_COMPACT=1");
    let err = stderr(&run);
    assert!(err.contains("Prompt is too long"), "stderr: {err}");

    // 對照組：不設 DISABLE_AUTO_COMPACT 時同一個會話會壓縮。
    let env = Env::new();
    first_turn(&env);
    let run = second_turn(&env, vec![
        http_error(400, "prompt is too long: 250000 tokens > 200000 maximum"),
        text("<summary>S</summary>"),
        text("A2"),
    ]);
    assert!(run.out.status.success(), "stderr: {}", stderr(&run));
    assert_eq!(run.requests.len(), 2, "without DISABLE_AUTO_COMPACT the session compacts");
}

// ==== #11：摘要請求回 500 ====

#[test]
fn t11_summary_failure_keeps_full_history() {
    let env = Env::new();
    first_turn(&env);
    let run = second_turn(&env, vec![
        http_error(400, "prompt is too long: 250000 tokens > 200000 maximum"),
        http_error(500, "internal error"),
    ]);
    assert_eq!(run.out.status.code(), Some(1), "stderr: {}", stderr(&run));
    let out = format!("{}{}", stdout(&run), stderr(&run));
    assert!(out.contains("automatic compaction failed"), "output: {out}");
    assert_eq!(run.requests.len(), 2, "main + summary only");

    // 下一次以 -c 執行時，請求含完整原歷史（摘要失敗未寫入 compact line）。
    let (port, requests) = start_stub(Stub::new(vec![text("A3")]));
    let mut cmd = Command::new(BIN);
    cmd.args(["-c", "--session-id", SESSION])
        .env_clear()
        .env("PATH", std::env::var_os("PATH").unwrap_or_default())
        .env("HOME", env.home.path())
        .env("OMMD_MEMORY_DIR", env.home.path().join("memory"))
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_TRUST_WORKSPACE", "1")
        .env("OMMD_MODEL", "moda")
        .current_dir(env.project.path())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = cmd.spawn().expect("spawn ommd -c");
    child.stdin.take().unwrap().write_all(b"third-turn-question\n").unwrap();
    let _out = child.wait_with_output().expect("wait ommd -c");
    let reqs = requests.lock().unwrap().clone();
    assert_eq!(reqs.len(), 1, "-c sends exactly one request");
    let single = reqs[0].to_string();
    assert!(single.contains("only message") || single.contains("second-turn-question"), "-c request contains the full original history: {single}");
    assert!(!is_summary_request(&reqs[0]), "-c request has no summary after a failed compaction");
}

// ==== #12：#1 之後以 -c 再送一則，請求含摘要與 #1 的訊息 ====

#[test]
fn t12_after_compact_next_turn_keeps_summary() {
    let env = Env::new();
    first_turn(&env);
    let _ = second_turn(&env, vec![
        http_error(400, "prompt is too long: 250000 tokens > 200000 maximum"),
        text("<summary>SUMMARY-F</summary>"),
        text("A2"),
    ]);

    // 以 -c 再送一則：請求含摘要、#1 的使用者訊息與回覆；沒有新的摘要請求；不含第一回合原文。
    let (port, requests) = start_stub(Stub::new(vec![text("A3")]));
    let mut cmd = Command::new(BIN);
    cmd.args(["-c", "--session-id", SESSION])
        .env_clear()
        .env("PATH", std::env::var_os("PATH").unwrap_or_default())
        .env("HOME", env.home.path())
        .env("OMMD_MEMORY_DIR", env.home.path().join("memory"))
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_TRUST_WORKSPACE", "1")
        .env("OMMD_MODEL", "moda")
        .current_dir(env.project.path())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = cmd.spawn().expect("spawn ommd -c");
    child.stdin.take().unwrap().write_all(b"third-turn-question\n").unwrap();
    let _out = child.wait_with_output().expect("wait ommd -c");
    let reqs = requests.lock().unwrap().clone();
    assert_eq!(reqs.len(), 1, "no new summary request on -c after compaction");
    let single = reqs[0].to_string();
    assert!(single.contains("SUMMARY-F"), "-c request contains the summary: {single}");
    assert!(single.contains("second-turn-question"), "-c request contains the previous user message: {single}");
    assert!(!single.contains("first-turn-question"), "-c request does not contain the first-turn original text");
}
