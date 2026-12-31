//! BOOT-2: end-to-end coverage of the agent tool loop behind `ommd --print`.
//!
//! All traffic goes to a scripted mock Anthropic Messages API on 127.0.0.1;
//! tests never touch a real endpoint, real credentials, or the real HOME.
//!
//! D-006 (2026-12-05): bare `ommd --print` now defaults to `--permission-prompts deny`
//! (CC parity). These tests exercise the tool loop itself, so they opt into
//! `--permission-prompts auto` explicitly.
//!
//! Acceptance criteria covered here (PM re-verifies post-deploy with the
//! installed binary):
//! - AC1/AC4: mock model issues two tool_use turns (read, then edit) before a
//!   final answer; the tool loop runs to completion and stdout carries the
//!   final answer; the target file is modified on disk.
//! - AC2: `bash` tool (`echo ok`) result is fed back; final answer contains `ok`.
//! - AC3: edit with a nonexistent / ambiguous `old_string` yields a tool error
//!   that is fed back to the model (visible in the next request body); the loop
//!   continues, no panic, file unchanged.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use tempfile::TempDir;

const BIN: &str = env!("CARGO_BIN_EXE_ommd");

fn isolated_dir(tag: &str) -> TempDir {
    tempfile::Builder::new()
        .prefix(&format!("ommd-boot2-{tag}-"))
        .tempdir()
        .expect("create isolated dir")
}

fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

/// Spawn a mock Anthropic Messages API on 127.0.0.1:0 that replies with the
/// `responses` in order. Request bodies are recorded into the returned shared
/// vec so tests can assert on what the client sent (tool_result payloads).
fn start_scripted_mock(responses: Vec<String>) -> (u16, Arc<Mutex<Vec<String>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock server");
    let port = listener.local_addr().expect("local addr").port();
    let requests = Arc::new(Mutex::new(Vec::new()));
    let reqs = Arc::clone(&requests);
    std::thread::spawn(move || {
        let mut idx = 0usize;
        for stream in listener.incoming().take(16) {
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
            let resp_body = responses.get(idx).cloned().unwrap_or_else(|| {
                r#"{"id":"msg_mock_fallback","type":"message","role":"assistant","model":"mock","content":[{"type":"text","text":"(mock script exhausted)"}],"stop_reason":"end_turn","usage":{"input_tokens":1,"output_tokens":1}}"#.to_string()
            });
            idx += 1;
            let resp = format!(
                "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
                resp_body.len(),
                resp_body
            );
            let _ = stream.write_all(resp.as_bytes());
            let _ = stream.flush();
        }
    });
    (port, requests)
}

fn tool_use_response(id: &str, name: &str, input: serde_json::Value) -> String {
    serde_json::json!({
        "id": "msg_mock",
        "type": "message",
        "role": "assistant",
        "model": "mock",
        "content": [{"type": "tool_use", "id": id, "name": name, "input": input}],
        "stop_reason": "tool_use",
        "usage": {"input_tokens": 1, "output_tokens": 1}
    })
    .to_string()
}

fn text_response(text: &str) -> String {
    serde_json::json!({
        "id": "msg_mock",
        "type": "message",
        "role": "assistant",
        "model": "mock",
        "content": [{"type": "text", "text": text}],
        "stop_reason": "end_turn",
        "usage": {"input_tokens": 1, "output_tokens": 1}
    })
    .to_string()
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
        .env("OMMD_TRUST_WORKSPACE", "1")
        .env_remove("OMMD_API_KEY")
        .env_remove("MODA_API_KEY")
        .env_remove("OMMD_SETTINGS_FILE")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    cmd
}

/// AC1 + AC4: read then edit (two tool_use turns) then final answer.
#[test]
fn ac1_ac4_read_edit_then_final_answer() {
    let work = isolated_dir("ac1-work");
    let target = work.path().join("target.txt");
    std::fs::write(&target, "hello foo world").expect("write target file");
    let target_str = target.to_str().unwrap().to_string();

    let script = vec![
        tool_use_response("toolu_1", "read", serde_json::json!({"path": target_str})),
        tool_use_response(
            "toolu_2",
            "edit",
            serde_json::json!({"path": target_str, "old_string": "foo", "new_string": "bar"}),
        ),
        text_response("已將 foo 改成 bar"),
    ];
    let (port, requests) = start_scripted_mock(script);

    let output = base_command("ac1", &format!("http://127.0.0.1:{port}"))
        .current_dir(&work)
        .args([
            "--print",
            &format!("讀 {target_str} 並把 foo 改成 bar"),
            "--permission-prompts",
            "auto",
            "--tools",
            "default",
        ])
        .output()
        .expect("spawn ommd");

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "exit code must be 0, got {:?}; stderr: {stderr}",
        output.status.code()
    );
    assert_eq!(
        std::fs::read_to_string(&target).unwrap(),
        "hello bar world",
        "edit tool must have replaced foo with bar"
    );
    assert!(
        stdout.contains("已將 foo 改成 bar"),
        "stdout must carry the final answer, got: {stdout:?}"
    );
    let captured = requests.lock().unwrap();
    assert!(
        captured.len() >= 3,
        "expected >= 3 model requests (initial + 2 tool rounds), got {}",
        captured.len()
    );
    assert!(
        captured[1].contains("hello foo world"),
        "second request must carry the read tool_result, got: {}",
        captured[1]
    );
    assert!(
        captured[2].contains("tool_result"),
        "third request must carry the edit tool_result, got: {}",
        captured[2]
    );
    // FR-200-05: prompts=auto must not print any per-call permission line.
    // Check for actual permission prompt lines, not just the string "auto-approved" which may appear in startup warning
    assert!(
        !stderr.contains("\nPermission required for: "),
        "stderr must not print permission prompt lines, got: {stderr:?}"
    );
    assert!(
        !stderr.contains("Allow this action? [y/n]: "),
        "stderr must not print permission prompt lines, got: {stderr:?}"
    );
}

/// AC2: bash tool runs `echo ok`; its output reaches the model and the final
/// answer (containing "ok") is printed.
#[test]
fn ac2_bash_echo_ok() {
    let script = vec![
        tool_use_response("toolu_1", "bash", serde_json::json!({"command": "echo ok"})),
        text_response("指令輸出為 ok"),
    ];
    let (port, requests) = start_scripted_mock(script);

    let output = base_command("ac2", &format!("http://127.0.0.1:{port}"))
        .args([
            "--print",
            "執行 echo ok 並回報結果",
            "--permission-prompts",
            "auto",
        ])
        .output()
        .expect("spawn ommd");

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "exit code must be 0, got {:?}; stderr: {stderr}",
        output.status.code()
    );
    assert!(
        stdout.contains("ok"),
        "stdout must contain 'ok', got: {stdout:?}"
    );
    let captured = requests.lock().unwrap();
    assert!(
        captured.len() >= 2,
        "expected >= 2 model requests, got {}",
        captured.len()
    );
    assert!(
        captured[1].contains("ok"),
        "second request must carry the bash tool_result containing 'ok', got: {}",
        captured[1]
    );
}

/// AC3 (missing string): edit with a nonexistent old_string -> tool error is
/// fed back to the model, the loop continues, file is unchanged, no panic.
#[test]
fn ac3_edit_missing_old_string_feeds_error_back() {
    let work = isolated_dir("ac3-work");
    let target = work.path().join("target.txt");
    std::fs::write(&target, "hello world").expect("write target file");
    let target_str = target.to_str().unwrap().to_string();

    let script = vec![
        tool_use_response(
            "toolu_1",
            "edit",
            serde_json::json!({"path": target_str, "old_string": "definitely_missing_xyz", "new_string": "bar"}),
        ),
        text_response("找不到該字串，無法修改"),
    ];
    let (port, requests) = start_scripted_mock(script);

    let output = base_command("ac3", &format!("http://127.0.0.1:{port}"))
        .current_dir(&work)
        .args([
            "--print",
            "把 definitely_missing_xyz 改成 bar",
            "--permission-prompts",
            "auto",
            "--tools",
            "default",
        ])
        .output()
        .expect("spawn ommd");

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "loop must continue and exit 0, got {:?}; stderr: {stderr}",
        output.status.code()
    );
    assert!(
        stdout.contains("找不到"),
        "stdout must carry the model's final answer, got: {stdout:?}"
    );
    assert_eq!(
        std::fs::read_to_string(&target).unwrap(),
        "hello world",
        "file must be unchanged when old_string is missing"
    );
    let captured = requests.lock().unwrap();
    assert!(
        captured.len() >= 2,
        "expected >= 2 model requests, got {}",
        captured.len()
    );
    assert!(
        captured[1].contains("String to replace not found in file"),
        "tool error must be fed back as tool_result, got: {}",
        captured[1]
    );
    assert!(
        !stderr.to_lowercase().contains("panic"),
        "must not panic, got: {stderr:?}"
    );
}

/// AC3 (ambiguous string): old_string occurring multiple times is rejected and
/// fed back to the model; the file is left unchanged.
#[test]
fn ac3_edit_ambiguous_old_string_feeds_error_back() {
    let work = isolated_dir("ac3-amb-work");
    let target = work.path().join("target.txt");
    std::fs::write(&target, "foo and foo").expect("write target file");
    let target_str = target.to_str().unwrap().to_string();

    let script = vec![
        tool_use_response(
            "toolu_1",
            "edit",
            serde_json::json!({"path": target_str, "old_string": "foo", "new_string": "bar"}),
        ),
        text_response("old_string 出現多次，無法安全取代"),
    ];
    let (port, requests) = start_scripted_mock(script);

    let output = base_command("ac3-amb", &format!("http://127.0.0.1:{port}"))
        .current_dir(&work)
        .args([
            "--print",
            "把 foo 改成 bar",
            "--permission-prompts",
            "auto",
            "--tools",
            "default",
        ])
        .output()
        .expect("spawn ommd");

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stdout.contains("old_string 出現多次"),
        "stdout must carry the model's final answer, got: {stdout:?}"
    );
    assert!(
        output.status.success(),
        "loop must continue and exit 0, got {:?}; stderr: {stderr}",
        output.status.code()
    );
    assert_eq!(
        std::fs::read_to_string(&target).unwrap(),
        "foo and foo",
        "file must be unchanged when old_string is ambiguous"
    );
    let captured = requests.lock().unwrap();
    assert!(
        captured.len() >= 2,
        "expected >= 2 model requests, got {}",
        captured.len()
    );
    assert!(
        captured[1].contains("matches of the string to replace"),
        "tool error must mention the ambiguity, got: {}",
        captured[1]
    );
}
