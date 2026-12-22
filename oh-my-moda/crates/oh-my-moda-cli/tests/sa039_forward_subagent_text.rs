//! SA-039／REQ-039：`--forward-subagent-text` 端到端（mock Messages API，不碰真實端點）。

use std::io::{Read, Write};
use std::net::TcpListener;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use tempfile::TempDir;

const BIN: &str = env!("CARGO_BIN_EXE_ommd");

fn isolated_dir(tag: &str) -> TempDir {
    tempfile::Builder::new()
        .prefix(&format!("ommd-sa039-{tag}-"))
        .tempdir()
        .expect("create isolated dir")
}

fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

/// A scripted reply. `sse` is served when the request asked for
/// `stream: true`, otherwise `json` is served (plain Messages API response).
#[derive(Clone)]
struct Scripted {
    sse: String,
    json: String,
}

/// Spawn a mock Anthropic Messages API. Request bodies are recorded.
/// Responds with SSE when the request contains `"stream":true`, otherwise a
/// plain JSON Messages API response.
fn start_sse_mock(responses: Vec<Scripted>) -> (u16, Arc<Mutex<Vec<String>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock server");
    let port = listener.local_addr().expect("local addr").port();
    let requests = Arc::new(Mutex::new(Vec::new()));
    let reqs = Arc::clone(&requests);
    std::thread::spawn(move || {
        let mut idx = 0usize;
        for stream in listener.incoming().take(32) {
            let Ok(mut stream) = stream else { break };
            let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(10)));
            let mut buf = Vec::with_capacity(4096);
            let mut tmp = [0u8; 8192];
            let mut content_length: Option<usize> = None;
            loop {
                match stream.read(&mut tmp) {
                    Ok(0) => break,
                    Ok(n) => {
                        buf.extend_from_slice(&tmp[..n]);
                        if content_length.is_none() {
                            if let Some(pos) = find_subslice(&buf, b"\r\n\r\n") {
                                let headers = String::from_utf8_lossy(&buf[..pos]);
                                for line in headers.lines() {
                                    let lower = line.to_ascii_lowercase();
                                    if let Some(v) = lower.strip_prefix("content-length:") {
                                        content_length = v.trim().parse::<usize>().ok();
                                    }
                                }
                                if content_length.is_none() {
                                    content_length = Some(0);
                                }
                            }
                        }
                        if let Some(cl) = content_length {
                            if let Some(pos) = find_subslice(&buf, b"\r\n\r\n") {
                                if buf.len() >= pos + 4 + cl {
                                    break;
                                }
                            }
                        }
                    }
                    Err(_) => break,
                }
            }
            // D-060：ommd 先打 GET /v1/models 取模型上限；回 404（＝清單沒有上限），不佔腳本回覆
            if buf.starts_with(b"GET ") {
                let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\ncontent-type: application/json\r\ncontent-length: 2\r\nconnection: close\r\n\r\n{}");
                let _ = stream.flush();
                continue;
            }
            if let Some(pos) = find_subslice(&buf, b"\r\n\r\n") {
                let body = String::from_utf8_lossy(&buf[pos + 4..]).to_string();
                reqs.lock().unwrap().push(body);
            }
            let scripted = responses
                .get(idx)
                .cloned()
                .unwrap_or_else(|| sse_text("(mock script exhausted)", 1, 1));
            let wants_stream = find_subslice(&buf, b"\"stream\":true").is_some()
                || find_subslice(&buf, b"\"stream\": true").is_some();
            let (ctype, body) = if wants_stream {
                ("text/event-stream", scripted.sse)
            } else {
                ("application/json", scripted.json)
            };
            idx += 1;
            let resp = format!(
                "HTTP/1.1 200 OK\r\ncontent-type: {}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
                ctype,
                body.len(),
                body
            );
            let _ = stream.write_all(resp.as_bytes());
            let _ = stream.flush();
        }
    });
    (port, requests)
}

fn sse_message(events: Vec<serde_json::Value>) -> String {
    events
        .into_iter()
        .map(|ev| {
            let ty = ev["type"].as_str().unwrap_or("message").to_string();
            format!("event: {}\ndata: {}\n\n", ty, ev)
        })
        .collect()
}

/// A minimal complete SSE stream plus the equivalent plain JSON response
/// for one assistant text turn.
fn sse_text(text: &str, input_tokens: u64, output_tokens: u64) -> Scripted {
    let sse = sse_message(vec![
        serde_json::json!({"type":"message_start","message":{"id":"msg_mock","type":"message","role":"assistant","model":"mock-model","content":[],"stop_reason":null,"usage":{"input_tokens":input_tokens,"output_tokens":1}}}),
        serde_json::json!({"type":"content_block_start","index":0,"content_block":{"type":"text","text":""}}),
        serde_json::json!({"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":text}}),
        serde_json::json!({"type":"content_block_stop","index":0}),
        serde_json::json!({"type":"message_delta","delta":{"stop_reason":"end_turn","stop_sequence":null},"usage":{"output_tokens":output_tokens}}),
        serde_json::json!({"type":"message_stop"}),
    ]);
    let json = serde_json::json!({
        "id": "msg_mock",
        "type": "message",
        "role": "assistant",
        "model": "mock-model",
        "content": [{"type": "text", "text": text}],
        "stop_reason": "end_turn",
        "stop_sequence": null,
        "usage": {"input_tokens": input_tokens, "output_tokens": output_tokens}
    })
    .to_string();
    Scripted { sse, json }
}

/// A complete SSE stream plus the equivalent plain JSON response for one
/// assistant turn containing a single tool_use block.
fn sse_tool_use(id: &str, name: &str, partial_json_chunks: &[&str]) -> Scripted {
    let input_raw: String = partial_json_chunks.concat();
    let input_value: serde_json::Value =
        serde_json::from_str(&input_raw).expect("tool_use input must be valid JSON");
    let mut events = vec![
        serde_json::json!({"type":"message_start","message":{"id":"msg_mock","type":"message","role":"assistant","model":"mock-model","content":[],"stop_reason":null,"usage":{"input_tokens":11,"output_tokens":1}}}),
        serde_json::json!({"type":"content_block_start","index":0,"content_block":{"type":"tool_use","id":id,"name":name,"input":{}}}),
    ];
    for chunk in partial_json_chunks {
        events.push(serde_json::json!({"type":"content_block_delta","index":0,"delta":{"type":"input_json_delta","partial_json":chunk}}));
    }
    events.push(serde_json::json!({"type":"content_block_stop","index":0}));
    events.push(serde_json::json!({"type":"message_delta","delta":{"stop_reason":"tool_use","stop_sequence":null},"usage":{"output_tokens":20}}));
    events.push(serde_json::json!({"type":"message_stop"}));
    let sse = sse_message(events);
    let json = serde_json::json!({
        "id": "msg_mock",
        "type": "message",
        "role": "assistant",
        "model": "mock-model",
        "content": [{"type": "tool_use", "id": id, "name": name, "input": input_value}],
        "stop_reason": "tool_use",
        "stop_sequence": null,
        "usage": {"input_tokens": 11, "output_tokens": 20}
    })
    .to_string();
    Scripted { sse, json }
}

fn base_command(tag: &str, base_url: &str) -> Command {
    let home = isolated_dir(&format!("{tag}-home"));
    let memory = isolated_dir(&format!("{tag}-memory"));
    let mut cmd = Command::new(BIN);
    cmd.env("HOME", home.path())
        .env("OMMD_MEMORY_DIR", memory.path())
        .env("OMMD_BASE_URL", base_url)
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_MODEL", "moda") // D-064: no implicit default model
        .env_remove("OMMD_API_KEY")
        .env_remove("MODA_API_KEY")
        .env_remove("OMMD_SETTINGS_FILE")
        .env_remove("OMMD_NONINTERACTIVE")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    cmd
}

fn run(cmd: &mut Command) -> (i32, String, String) {
    let out = cmd.output().expect("spawn ommd");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}


/// Main agent calls the Agent tool (toolu_parent), the subagent answers with
/// text, then the main agent finishes. Returns parsed stream-json lines.
fn run_agent_tool_flow(tag: &str, extra: &[&str]) -> Vec<serde_json::Value> {
    let responses = vec![
        sse_tool_use(
            "toolu_parent",
            "Agent",
            &["{\"description\":\"probe\",\"prompt\":\"say SUBAGENT-TEXT\",\"subagent_type\":\"general-purpose\"}"],
        ),
        sse_text("SUBAGENT-TEXT", 5, 2),
        sse_text("MAIN-DONE", 9, 2),
    ];
    let (port, _reqs) = start_sse_mock(responses);
    let url = format!("http://127.0.0.1:{}", port);
    let mut cmd = base_command(tag, &url);
    cmd.arg("-p").arg("delegate").arg("--permission-prompts").arg("auto");
    for a in extra {
        cmd.arg(a);
    }
    let (code, stdout, stderr) = run(&mut cmd);
    assert_eq!(code, 0, "stderr: {stderr}\nstdout: {stdout}");
    stdout
        .lines()
        .filter(|l| l.trim_start().starts_with('{'))
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect()
}

fn forwarded(lines: &[serde_json::Value]) -> Vec<&serde_json::Value> {
    lines
        .iter()
        .filter(|l| l["parent_tool_use_id"].is_string())
        .collect()
}

// AC-039-01／02：stream-json＋--forward-subagent-text → 子代理 text 以 assistant 訊息輸出，
// 頂層 parent_tool_use_id 為呼叫它的 Agent tool_use id（對標 Claude Code SDK 訊息格式）。
#[test]
fn sa039_forwards_subagent_text_with_parent_tool_use_id() {
    let lines = run_agent_tool_flow(
        "fwd-on",
        &["--output-format", "stream-json", "--forward-subagent-text"],
    );
    let fwd = forwarded(&lines);
    let sub = fwd
        .iter()
        .find(|l| l["type"] == "assistant" && l.to_string().contains("SUBAGENT-TEXT"))
        .unwrap_or_else(|| panic!("no forwarded subagent assistant message: {lines:#?}"));
    assert_eq!(sub["parent_tool_use_id"], "toolu_parent");
    assert_eq!(sub["message"]["role"], "assistant");
    // 主代理自己的訊息 parent_tool_use_id 為 null
    let main = lines
        .iter()
        .find(|l| l["type"] == "assistant" && l.to_string().contains("MAIN-DONE"))
        .expect("main assistant message");
    assert!(main["parent_tool_use_id"].is_null(), "main: {main}");
}

// AC-039-03：未加 --forward-subagent-text → 不轉發子代理訊息。
#[test]
fn sa039_no_forward_without_flag() {
    let lines = run_agent_tool_flow("fwd-off", &["--output-format", "stream-json"]);
    assert!(forwarded(&lines).is_empty(), "unexpected forwarded: {lines:#?}");
}

// AC-039-03：非 stream-json 時使用 --forward-subagent-text → 拒絕（不轉發）。
#[test]
fn sa039_flag_requires_print_stream_json() {
    let (port, _reqs) = start_sse_mock(vec![sse_text("x", 1, 1)]);
    let url = format!("http://127.0.0.1:{}", port);
    let (code, stdout, stderr) = run(base_command("fwd-text", &url)
        .arg("-p")
        .arg("hi")
        .arg("--forward-subagent-text"));
    assert_ne!(code, 0, "stdout: {stdout}");
    assert!(stderr.contains("forward-subagent-text"), "stderr: {stderr}");
}

// `ommd forward-subagent`：子代理實際執行，輸出依 metadata.forward_to 寫入檔案。
#[test]
fn sa039_forward_subagent_command_writes_file() {
    let (port, _reqs) = start_sse_mock(vec![sse_text("SUB-FILE-OUT", 3, 2)]);
    let url = format!("http://127.0.0.1:{}", port);
    let dir = isolated_dir("fwd-file-out");
    let path = dir.path().join("forward.log");
    let meta = serde_json::json!({"forward_to": "file", "file_path": path}).to_string();
    let (code, stdout, stderr) = run(base_command("fwd-file", &url)
        .arg("forward-subagent")
        .arg("--subagent-type")
        .arg("general-purpose")
        .arg("--prompt")
        .arg("probe")
        .arg("--metadata")
        .arg(&meta));
    assert_eq!(code, 0, "stderr: {stderr}");
    assert!(stdout.contains("\"status\": \"completed\""), "stdout: {stdout}\nstderr: {stderr}");
    let written = std::fs::read_to_string(&path).expect("forward file written");
    assert_eq!(written, "SUB-FILE-OUT");
}

// `ommd forward-subagent`：forward_to=stdout 時子代理輸出直接印到 stdout。
#[test]
fn sa039_forward_subagent_command_stdout() {
    let (port, _reqs) = start_sse_mock(vec![sse_text("SUB-STDOUT-OUT", 3, 2)]);
    let url = format!("http://127.0.0.1:{}", port);
    let (code, stdout, stderr) = run(base_command("fwd-stdout", &url)
        .arg("forward-subagent")
        .arg("--subagent-type")
        .arg("general-purpose")
        .arg("--prompt")
        .arg("probe")
        .arg("--metadata")
        .arg("{\"forward_to\":\"stdout\"}"));
    assert_eq!(code, 0, "stderr: {stderr}");
    assert!(stdout.lines().any(|l| l == "SUB-STDOUT-OUT"), "stdout: {stdout}\nstderr: {stderr}");
}
