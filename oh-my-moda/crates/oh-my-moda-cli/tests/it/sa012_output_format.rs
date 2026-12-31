//! SA-012: non-interactive `--print` / `--output-format` / stream-json coverage.
//!
//! All traffic goes to a scripted mock Anthropic Messages API speaking SSE on
//! 127.0.0.1; tests never touch a real endpoint, real credentials, or the real
//! HOME. Covers AC-012-01..10 as far as they are automatable without a real
//! model.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use tempfile::TempDir;

const BIN: &str = env!("CARGO_BIN_EXE_ommd");

fn isolated_dir(tag: &str) -> TempDir {
    tempfile::Builder::new()
        .prefix(&format!("ommd-sa012-{tag}-"))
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
        .env("OMMD_MODEL", "moda")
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

#[test]
fn sa012_bool_flag_positional_prompt() {
    let (port, _reqs) = start_sse_mock(vec![sse_text("mock says hi", 7, 3)]);
    let url = format!("http://127.0.0.1:{}", port);
    let (code, stdout, stderr) = run(base_command("bool-flag", &url).arg("-p").arg("hello there"));
    assert_eq!(code, 0, "stdout: {}", stdout);
    assert!(stdout.contains("mock says hi"), "stdout was: {stdout}");
}

#[test]
fn sa012_flag_and_positional_interleaved() {
    // AC-012-01: flags and positional args may be freely interleaved.
    let (port, _reqs) = start_sse_mock(vec![sse_text("interleaved ok", 7, 3)]);
    let url = format!("http://127.0.0.1:{}", port);
    let (code, stdout, _stderr) = run(base_command("interleave", &url).arg("hello").arg("-p"));
    assert_eq!(code, 0, "stdout: {}", stdout);
    assert!(stdout.contains("interleaved ok"), "stdout was: {stdout}");
}

#[test]
fn sa012_stdin_prompt_when_no_positional() {
    let (port, _reqs) = start_sse_mock(vec![sse_text("from stdin", 7, 3)]);
    let url = format!("http://127.0.0.1:{}", port);
    let home = isolated_dir("stdin-home");
    let memory = isolated_dir("stdin-memory");
    let mut cmd = Command::new(BIN);
    cmd.arg("-p")
        .env("HOME", home.path())
        .env("OMMD_MEMORY_DIR", memory.path())
        .env("OMMD_BASE_URL", &url)
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_MODEL", "moda")
        .env_remove("OMMD_API_KEY")
        .env_remove("MODA_API_KEY")
        .env_remove("OMMD_SETTINGS_FILE")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = cmd.spawn().expect("spawn");
    child
        .stdin
        .as_mut()
        .unwrap()
        .write_all(b"hello via stdin")
        .unwrap();
    let out = child.wait_with_output().expect("wait");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(
        out.status.code(),
        Some(0),
        "stderr was: {stderr}\nstdout was: {stdout}"
    );
    assert!(stdout.contains("from stdin"), "stdout was: {stdout}");
}

#[test]
fn sa012_deprecated_print_value_still_works_with_warning() {
    let (port, _reqs) = start_sse_mock(vec![sse_text("deprecated answer", 7, 3)]);
    let url = format!("http://127.0.0.1:{}", port);
    let (code, stdout, stderr) = run(base_command("deprecated-space", &url)
        .arg("--print")
        .arg("hello"));
    assert_eq!(code, 0);
    assert!(stdout.contains("deprecated answer"), "stdout was: {stdout}");
    assert!(stderr.contains("deprecated"), "stderr was: {stderr}");

    // --print=<value> spelling
    let (port2, _reqs2) = start_sse_mock(vec![sse_text("deprecated-eq answer", 7, 3)]);
    let url2 = format!("http://127.0.0.1:{}", port2);
    let (code2, stdout2, stderr2) = run(base_command("deprecated-eq", &url2).arg("--print=hello"));
    assert_eq!(code2, 0);
    assert!(
        stdout2.contains("deprecated-eq answer"),
        "stdout was: {stdout2}"
    );
    assert!(stderr2.contains("deprecated"), "stderr was: {stderr2}");
}

#[test]
fn sa012_print_without_prompt_exits_2() {
    let (port, _reqs) = start_sse_mock(vec![]);
    let url = format!("http://127.0.0.1:{}", port);
    // stdin is Stdio::null() in base_command, so no prompt available
    let (code, _stdout, stderr) = run(base_command("noprompt", &url).arg("-p"));
    assert_eq!(code, 2);
    assert!(
        stderr.contains("--print requires a prompt"),
        "stderr was: {stderr}"
    );
}

#[test]
fn sa012_output_format_without_print_is_ignored() {
    let (port, _reqs) = start_sse_mock(vec![]);
    let url = format!("http://127.0.0.1:{}", port);
    let (code, _stdout, stderr) = run(base_command("fmt-requires-print", &url)
        .arg("--trust-workspace")
        .arg("--output-format")
        .arg("json"));
    // SA-031：互動模式忽略這個旗標；此處 stdin 是 /dev/null，所以照一般情況回報沒有 prompt
    assert_eq!(code, 2);
    assert!(stderr.contains("no prompt given") && !stderr.contains("--output-format"), "stderr was: {stderr}");
}

#[test]
fn sa012_invalid_output_format_exits_1() {
    let (port, _reqs) = start_sse_mock(vec![]);
    let url = format!("http://127.0.0.1:{}", port);
    let (code, _stdout, stderr) = run(base_command("bad-format", &url)
        .arg("-p")
        .arg("hi")
        .arg("--output-format")
        .arg("yaml"));
    assert_eq!(code, 1);
    assert!(
        stderr.contains("text") && stderr.contains("json") && stderr.contains("stream-json"),
        "stderr should list the valid values, was: {stderr}"
    );
}

#[test]
fn sa012_include_partial_messages_requires_stream_json() {
    let (port, _reqs) = start_sse_mock(vec![]);
    let url = format!("http://127.0.0.1:{}", port);
    let (code, _stdout, stderr) = run(base_command("partial-default", &url)
        .arg("-p")
        .arg("hi")
        .arg("--include-partial-messages"));
    assert_eq!(code, 2);
    assert_eq!(
        stderr.trim(),
        "--include-partial-messages requires --output-format stream-json"
    );

    let (port2, _reqs2) = start_sse_mock(vec![]);
    let url2 = format!("http://127.0.0.1:{}", port2);
    let (code2, _stdout2, stderr2) = run(base_command("partial-json", &url2)
        .arg("-p")
        .arg("hi")
        .arg("--output-format")
        .arg("json")
        .arg("--include-partial-messages"));
    assert_eq!(code2, 2);
    assert_eq!(
        stderr2.trim(),
        "--include-partial-messages requires --output-format stream-json"
    );
}

#[test]
fn sa012_json_output_shape() {
    let (port, _reqs) = start_sse_mock(vec![sse_text("json answer", 11, 5)]);
    let url = format!("http://127.0.0.1:{}", port);
    let (code, stdout, stderr) = run(base_command("json-shape", &url)
        .arg("-p")
        .arg("hello")
        .arg("--output-format")
        .arg("json"));
    assert_eq!(code, 0, "stderr: {stderr}");
    let v: serde_json::Value =
        serde_json::from_str(stdout.trim()).expect("stdout must be one JSON object");
    assert_eq!(v["type"], "result");
    assert_eq!(v["subtype"], "success");
    assert_eq!(v["is_error"], false);
    assert_eq!(v["result"], "json answer");
    assert_eq!(v["num_turns"], 1);
    assert!(
        v["session_id"]
            .as_str()
            .map(|s| !s.is_empty())
            .unwrap_or(false)
    );
    assert_eq!(v["usage"]["input_tokens"], 11);
    assert_eq!(v["usage"]["output_tokens"], 5);
    assert!(v["duration_ms"].as_u64().is_some());
    // 沒有單價的模型以預設價估算：input 每 1M 為 4 美元，output 為 20 美元（SA-034）。
    let cost = v["total_cost_usd"].as_f64().unwrap();
    assert!((cost - (11.0 * 4.0 + 5.0 * 20.0) / 1e6).abs() < 1e-12, "{v}");
}

#[test]
fn sa012_stream_json_event_sequence() {
    let (port, _reqs) = start_sse_mock(vec![sse_text("stream answer", 13, 5)]);
    let url = format!("http://127.0.0.1:{}", port);
    let (code, stdout, stderr) = run(base_command("stream-seq", &url)
        .arg("-p")
        .arg("hello")
        .arg("--output-format")
        .arg("stream-json"));
    assert_eq!(code, 0, "stderr: {stderr}");
    let lines: Vec<serde_json::Value> = stdout
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).expect("every stream-json line must be valid JSON"))
        .collect();
    assert!(
        lines.len() >= 3,
        "expected at least system/assistant/result, got {}",
        lines.len()
    );

    // system init first and unique
    assert_eq!(lines[0]["type"], "system");
    assert_eq!(lines[0]["subtype"], "init");
    assert!(
        lines[0]["session_id"]
            .as_str()
            .map(|s| !s.is_empty())
            .unwrap_or(false)
    );
    assert!(
        lines[0]["model"]
            .as_str()
            .map(|s| !s.is_empty())
            .unwrap_or(false)
    );
    let init_count = lines.iter().filter(|l| l["type"] == "system" && l["subtype"] == "init").count();
    assert_eq!(init_count, 1, "exactly one init event expected");

    // assistant events present
    let assistant = lines.iter().filter(|l| l["type"] == "assistant").count();
    assert_eq!(assistant, 1, "exactly one assistant event expected");
    let assistant_event = lines.iter().find(|l| l["type"] == "assistant").unwrap();
    assert_eq!(assistant_event["message"]["role"], "assistant");
    assert_eq!(assistant_event["message"]["usage"]["input_tokens"], 13);

    // result last and unique
    let last = lines.last().unwrap();
    assert_eq!(last["type"], "result");
    let result_count = lines.iter().filter(|l| l["type"] == "result").count();
    assert_eq!(result_count, 1, "exactly one result event expected");
    assert_eq!(last["subtype"], "success");
    assert_eq!(last["is_error"], false);
    assert_eq!(last["num_turns"], 1);
    assert_eq!(last["result"], "stream answer");
    assert_eq!(last["usage"]["input_tokens"], 13);
    assert_eq!(last["usage"]["output_tokens"], 5);
}

#[test]
fn sa012_stream_json_tool_loop_and_env_visibility() {
    // Turn 1: model calls bash with `printenv OMMD_NONINTERACTIVE`; turn 2: final text.
    let responses = vec![
        sse_tool_use(
            "toolu_01",
            "bash",
            &["{\"command\": \"printenv OMMD_NONINTERACTIVE\"}"],
        ),
        sse_text("done", 17, 2),
    ];
    let (port, reqs) = start_sse_mock(responses);
    let url = format!("http://127.0.0.1:{}", port);
    let (code, stdout, stderr) = run(base_command("tool-loop", &url)
        .arg("-p")
        .arg("check the env var")
        .arg("--output-format")
        .arg("stream-json")
        // D-006: --print 預設 deny；本測試驗證工具迴圈與環境變數可見性，需明示 opt-in
        .arg("--permission-prompts")
        .arg("auto"));
    assert_eq!(code, 0, "stderr: {stderr}");
    let lines: Vec<serde_json::Value> = stdout
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).expect("every stream-json line must be valid JSON"))
        .collect();

    let types: Vec<&str> = lines
        .iter()
        .map(|l| l["type"].as_str().unwrap_or("?"))
        .collect();
    // system ... assistant(tool_use) ... user(tool_result) ... assistant(text) ... result
    assert_eq!(types.first(), Some(&"system"));
    assert_eq!(types.last(), Some(&"result"));
    let assistant_idx: Vec<usize> = lines
        .iter()
        .enumerate()
        .filter(|(_, l)| l["type"] == "assistant")
        .map(|(i, _)| i)
        .collect();
    assert_eq!(
        assistant_idx.len(),
        2,
        "expected two assistant events, got {:?}",
        types
    );
    let user_idx: Vec<usize> = lines
        .iter()
        .enumerate()
        .filter(|(_, l)| l["type"] == "user")
        .map(|(i, _)| i)
        .collect();
    assert_eq!(
        user_idx.len(),
        1,
        "expected one user(tool_result) event, got {:?}",
        types
    );
    assert!(
        assistant_idx[0] < user_idx[0] && user_idx[0] < assistant_idx[1],
        "expected ordering assistant -> user -> assistant, got {:?}",
        types
    );

    let user_event = &lines[user_idx[0]];
    assert_eq!(user_event["message"]["role"], "user");
    let content = &user_event["message"]["content"][0];
    assert_eq!(content["type"], "tool_result");
    assert_eq!(content["tool_use_id"], "toolu_01");
    let tool_payload: serde_json::Value = serde_json::from_str(
        content["content"]
            .as_str()
            .expect("tool_result content string"),
    )
    .expect("tool result content must be JSON");
    assert_eq!(
        tool_payload["stdout"].as_str().unwrap_or("").trim(),
        "1",
        "OMMD_NONINTERACTIVE must be visible to tool subprocesses"
    );

    let result = lines.last().unwrap();
    assert_eq!(result["num_turns"], 2);
    assert_eq!(result["is_error"], false);

    // The second request recorded by the mock must carry the tool_result back.
    let recorded = reqs.lock().unwrap().clone();
    assert_eq!(recorded.len(), 2, "expected two model requests");
    assert!(
        recorded[1].contains("tool_result"),
        "second request must include tool_result"
    );
}

#[test]
fn sa012_stream_json_include_partial_messages() {
    let (port, _reqs) = start_sse_mock(vec![sse_text("partial answer", 5, 2)]);
    let url = format!("http://127.0.0.1:{}", port);
    let (code, stdout, stderr) = run(base_command("partial-ok", &url)
        .arg("-p")
        .arg("hello")
        .arg("--output-format")
        .arg("stream-json")
        .arg("--include-partial-messages"));
    assert_eq!(code, 0, "stderr: {stderr}");
    let lines: Vec<serde_json::Value> = stdout
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).expect("every stream-json line must be valid JSON"))
        .collect();
    let partials: Vec<&serde_json::Value> = lines
        .iter()
        .filter(|l| l["type"] == "stream_event")
        .collect();
    assert!(
        !partials.is_empty(),
        "expected raw stream_event events in output"
    );
    for p in &partials {
        assert!(
            p["event"].is_object(),
            "stream_event must carry the raw SSE event object"
        );
        assert!(
            p["event"]["type"].as_str().is_some(),
            "raw event must have a type"
        );
    }
    // AC-012-07 requires at least one content_block_delta whose delta is a text_delta.
    let text_delta = partials.iter().any(|p| {
        p["event"]["type"] == "content_block_delta" && p["event"]["delta"]["type"] == "text_delta"
    });
    assert!(
        text_delta,
        "expected at least one stream_event with content_block_delta/text_delta"
    );
}

#[test]
fn sa012_json_error_unreachable_endpoint() {
    // Port 1 is never handed out by `:0`, so no parallel test can be listening on it.
    let (code, stdout, _stderr) = run(base_command("unreachable", "http://127.0.0.1:1")
        .env("CLAUDE_CODE_MAX_RETRIES", "1") // D-106：預設重試 10 次約需 160 秒
        .arg("-p")
        .arg("hello")
        .arg("--output-format")
        .arg("json"));
    assert_eq!(code, 1);
    let v: serde_json::Value =
        serde_json::from_str(stdout.trim()).expect("stdout must be one JSON object");
    assert_eq!(v["is_error"], true);
    assert_eq!(v["subtype"], "success"); // D-390：API 錯誤
    assert_eq!(v["type"], "result");
    assert!(v["result"].as_str().unwrap_or("").len() > 0);
}

#[test]
fn sa012_error_max_turns() {
    // `-p` 預設已無上限（REQ-196 FR-196-01／07a）：改以 --max-turns 10 主動設上限，
    // 九次不同參數的 tool_use 後，第 10 次請求即 wrap-up（計入上限，Lead OQ-2(b)），
    // 其 tool_use 被忽略、以本地摘要收尾並以 error_max_turns 結束。（Args 仍需每次不同，否則 D-005 無進度偵測會先以
    // error_during_execution 中止。）
    let responses: Vec<Scripted> = (0..10)
        .map(|i| {
            sse_tool_use(
                &format!("toolu_{:02}", i),
                "bash",
                &[&format!("{{\"command\": \"true-{i}\"}}")],
            )
        })
        .collect();
    let (port, reqs) = start_sse_mock(responses);
    let url = format!("http://127.0.0.1:{}", port);
    let (code, stdout, _stderr) = run(base_command("max-turns", &url)
        .arg("-p")
        .arg("loop forever")
        .arg("--output-format")
        .arg("json")
        .arg("--max-turns")
        .arg("10"));
    assert_eq!(code, 1);
    let v: serde_json::Value =
        serde_json::from_str(stdout.trim()).expect("stdout must be one JSON object");
    assert_eq!(v["is_error"], true);
    assert_eq!(v["subtype"], "error_max_turns");
    // REQ-196：wrap-up 計入上限（共 10 次請求）；result 帶錯誤訊息契約與收尾。
    assert_eq!(reqs.lock().unwrap().len(), 10);
    let result = v["result"].as_str().unwrap_or("");
    assert!(result.contains("--max-turns") && result.contains("OMMD_MAX_ITERATIONS") && result.contains("Wrap-up:"), "{result}");
}

/// REQ-196 Redo：`-p --max-turns 3` 文字模式——共 3 次模型請求（wrap-up 計入上限，Lead OQ-2(b)），
/// exit≠0，stderr 同含上限值、`--max-turns`、`OMMD_MAX_ITERATIONS` 與優先序（AC-196-02／11、FR-196-06）。
#[test]
fn sa196_text_mode_max_turns_contract() {
    let responses: Vec<Scripted> = (0..10)
        .map(|i| sse_tool_use(&format!("toolu_{i:02}"), "bash", &[&format!("{{\"command\": \"true-{i}\"}}")]))
        .collect();
    let (port, reqs) = start_sse_mock(responses);
    let url = format!("http://127.0.0.1:{}", port);
    let (code, _stdout, stderr) = run(base_command("max-turns-text", &url)
        .env_remove("OMMD_MAX_ITERATIONS")
        .env_remove("OMD_MAX_ITERATIONS")
        .args(["-p", "loop forever", "--max-turns", "3"]));
    assert_ne!(code, 0);
    assert_eq!(reqs.lock().unwrap().len(), 3, "3 model requests including the wrap-up");
    for needle in ["maximum iterations (3)", "--max-turns", "OMMD_MAX_ITERATIONS", "Limit precedence", "Wrap-up:"] {
        assert!(stderr.contains(needle), "missing {needle:?} in stderr: {stderr}");
    }
}

/// REQ-196 AC-196-08：`--help` 揭露 `--max-turns`、兩個環境變數名、優先序與各模式預設值。
#[test]
fn sa196_help_discloses_max_turns_precedence() {
    let (code, stdout, _) = run(Command::new(BIN).arg("--help").stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()));
    assert_eq!(code, 0);
    for needle in ["--max-turns", "OMMD_MAX_ITERATIONS", "OMD_MAX_ITERATIONS", "precedence", "unlimited", "1000"] {
        assert!(stdout.contains(needle), "missing {needle:?} in --help: {stdout}");
    }
}
