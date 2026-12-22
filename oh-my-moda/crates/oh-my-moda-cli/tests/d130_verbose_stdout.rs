//! D-130：`-p --verbose` 的 tracing 紀錄寫 stderr，stdout 只留輸出內容。
//!
//! 模型為 127.0.0.1 stub（固定 SSE 回覆）；HOME、記憶目錄、工作目錄皆為 tempdir，金鑰為假值。

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::{Command, Stdio};

const BIN: &str = env!("CARGO_BIN_EXE_ommd");
const REPLY: &str = "d130 stub reply";

fn sse_reply() -> String {
    [
        serde_json::json!({"type":"message_start","message":{"id":"msg_mock","type":"message","role":"assistant","model":"mock-model","content":[],"stop_reason":null,"usage":{"input_tokens":1,"output_tokens":1}}}),
        serde_json::json!({"type":"content_block_start","index":0,"content_block":{"type":"text","text":""}}),
        serde_json::json!({"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":REPLY}}),
        serde_json::json!({"type":"content_block_stop","index":0}),
        serde_json::json!({"type":"message_delta","delta":{"stop_reason":"end_turn","stop_sequence":null},"usage":{"output_tokens":1}}),
        serde_json::json!({"type":"message_stop"}),
    ]
    .iter()
    .map(|ev| format!("event: {}\ndata: {ev}\n\n", ev["type"].as_str().unwrap()))
    .collect()
}

fn json_reply() -> String {
    serde_json::json!({
        "id": "msg_mock", "type": "message", "role": "assistant", "model": "mock-model",
        "content": [{"type": "text", "text": REPLY}],
        "stop_reason": "end_turn", "stop_sequence": null,
        "usage": {"input_tokens": 1, "output_tokens": 1}
    })
    .to_string()
}

fn handle(stream: TcpStream) -> std::io::Result<()> {
    let mut reader = BufReader::new(stream);
    let mut request_line = String::new();
    reader.read_line(&mut request_line)?;
    let mut content_length = 0usize;
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line)? == 0 || line.trim().is_empty() {
            break;
        }
        if let Some(v) = line.to_ascii_lowercase().strip_prefix("content-length:") {
            content_length = v.trim().parse().unwrap_or(0);
        }
    }
    let mut body = vec![0u8; content_length];
    reader.read_exact(&mut body)?;
    // GET /v1/models 回 404（＝清單沒有模型上限）
    let (status, ctype, reply) = if request_line.starts_with("GET ") {
        ("404 Not Found", "application/json", "{}".to_string())
    } else {
        let request: serde_json::Value = serde_json::from_slice(&body).unwrap_or_default();
        if request["stream"] == true {
            ("200 OK", "text/event-stream", sse_reply())
        } else {
            ("200 OK", "application/json", json_reply())
        }
    };
    let mut stream = reader.into_inner();
    write!(
        stream,
        "HTTP/1.1 {status}\r\ncontent-type: {ctype}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{reply}",
        reply.len()
    )?;
    stream.flush()
}

fn start_stub() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind stub");
    let port = listener.local_addr().expect("local addr").port();
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let _ = handle(stream);
        }
    });
    port
}

/// 以 `-p` 跑一次，回傳 (stdout, stderr)。
fn run(format: &str, verbose: bool) -> (String, String) {
    let home = tempfile::tempdir().unwrap();
    let memory = tempfile::tempdir().unwrap();
    let work = tempfile::tempdir().unwrap();
    let mut cmd = Command::new(BIN);
    for (key, _) in std::env::vars_os() {
        let name = key.to_string_lossy();
        if ["ANTHROPIC_", "OMMD_", "OMD_", "CLAUDE", "MODA_"].iter().any(|p| name.starts_with(p)) {
            cmd.env_remove(&key);
        }
    }
    cmd.args(["-p", "say hi", "--output-format", format])
        .env("HOME", home.path())
        .env("OMMD_MEMORY_DIR", memory.path())
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{}", start_stub()))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_MODEL", "moda")
        .current_dir(work.path())
        .stdin(Stdio::null());
    if verbose {
        cmd.arg("--verbose");
    }
    let out = cmd.output().expect("run ommd");
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(out.status.success(), "exit={:?}\nstdout={stdout}\nstderr={stderr}", out.status);
    (stdout, stderr)
}

fn assert_traces_on_stderr(stderr: &str) {
    assert!(stderr.contains("TRACE") && stderr.contains("Verbose mode enabled"), "TRACE missing on stderr: {stderr}");
    assert!(stderr.contains("DEBUG"), "DEBUG missing on stderr: {stderr}");
}

#[test]
fn d130_stream_json_verbose_stdout_is_pure_jsonl() {
    let (plain, _) = run("stream-json", false);
    let (stdout, stderr) = run("stream-json", true);
    for line in stdout.lines() {
        assert!(serde_json::from_str::<serde_json::Value>(line).is_ok(), "non-JSON stdout line: {line}");
    }
    assert_eq!(stdout.lines().count(), plain.lines().count(), "plain={plain}\nverbose={stdout}");
    assert!(stdout.contains(REPLY), "{stdout}");
    assert_traces_on_stderr(&stderr);
}

#[test]
fn d130_json_verbose_stdout_is_single_json() {
    let (stdout, stderr) = run("json", true);
    let value: serde_json::Value =
        serde_json::from_str(&stdout).unwrap_or_else(|e| panic!("stdout is not one JSON ({e}): {stdout}"));
    assert_eq!(value["result"], REPLY, "{value}");
    assert_traces_on_stderr(&stderr);
}

#[test]
fn d130_text_verbose_stdout_is_only_the_reply() {
    let (stdout, stderr) = run("text", true);
    assert_eq!(stdout.trim_end(), REPLY);
    assert_traces_on_stderr(&stderr);
}
