//! SA-153 end-to-end (non-interactive) permission behavior.
//!
//! Coverage:
//! - AC-153-02 / AC-153-10: a `permissions.deny` rule blocks the Bash tool
//!   call; the tool never runs; the denial handed back to the model contains
//!   "denied by settings" and the deny rule text; the loop continues and the
//!   final answer is printed.
//! - AC-153-04: an unparseable settings file puts the session into
//!   fail-closed mode; even `--permission-prompts auto` cannot authorize a
//!   tool call; stderr reports the fail-closed condition.
//! - AC-153-06 (user): deprecated `--permission-prompts user` (= host, REQ-043)
//!   with `--print` and no prompt tool refuses the first permission-needing call
//!   immediately instead of blocking or spinning on EOF; the loop completes.
//! - AC-153-06 (deny): deprecated `--permission-prompts deny` (= none) refuses
//!   the call; the tool never runs; the tool_result says "denied automatically";
//!   the loop continues and completes.
//! - AC-153-08: an `ask` rule in `--print` (non-interactive) refuses the call,
//!   feeds an is_error tool_result back, and the loop continues.
//!
//! - REQ-043: bare `--print` (no `--permission-prompts`) defaults to host with
//!   no handler (CC `-p` parity); tool calls are refused ("needs approval");
//!   `--permission-prompts auto` remains an explicit opt-in that allows them.
//!
//! All traffic goes to a scripted mock Anthropic Messages API on 127.0.0.1;
//! tests never touch a real endpoint, real credentials, or the real HOME.
//! Settings are passed to the child via `cmd.env` (never via process-wide
//! `std::env::set_var`), so tests in this binary cannot contaminate each
//! other.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tempfile::TempDir;

const BIN: &str = env!("CARGO_BIN_EXE_ommd");
const DEADLINE: Duration = Duration::from_secs(15);

fn isolated_dir(tag: &str) -> TempDir {
    tempfile::Builder::new()
        .prefix(&format!("ommd-sa153-{tag}-"))
        .tempdir()
        .expect("create isolated dir")
}

fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

/// Same scripted-mock pattern as boot2_tool_loop.rs: reply with `responses`
/// in order; record request bodies for later assertions.
fn start_scripted_mock(responses: Vec<String>) -> (u16, Arc<Mutex<Vec<String>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock server");
    let port = listener.local_addr().expect("local addr").port();
    let requests = Arc::new(Mutex::new(Vec::new()));
    let reqs = Arc::clone(&requests);
    std::thread::spawn(move || {
        let mut idx = 0usize;
        for stream in listener.incoming().take(16) {
            let Ok(mut stream) = stream else { break };
            let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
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

struct Fixture {
    requests: Arc<Mutex<Vec<String>>>,
    _home: TempDir,
    _work: TempDir,
    _memory: TempDir,
    home: std::path::PathBuf,
    work: std::path::PathBuf,
}

/// Spawn `ommd --print` against a scripted mock. `settings_content == Some(...)`
/// writes it to an isolated settings file and points `OMMD_SETTINGS_FILE` at it;
/// `None` removes the variable (factory defaults). `prompts` overrides
/// `--permission-prompts` when set.
fn fixture(
    tag: &str,
    settings_content: Option<&str>,
    prompts: Option<&str>,
    script: Vec<String>,
) -> (Fixture, std::process::Child) {
    let home = isolated_dir(&format!("{tag}-home"));
    let memory = isolated_dir(&format!("{tag}-memory"));
    let work = isolated_dir(&format!("{tag}-work"));
    let (port, requests) = start_scripted_mock(script);

    let mut cmd = Command::new(BIN);
    cmd.arg("--print")
        .arg("run the requested tool then reply done")
        .env("HOME", home.path())
        .env("OMMD_MEMORY_DIR", memory.path())
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_MODEL", "moda") // D-064: no implicit default model
        .env_remove("OMMD_API_KEY")
        .env_remove("MODA_API_KEY")
        .env_remove("OMMD_MANAGED_SETTINGS_FILE")
        .current_dir(work.path())
        .stdin(Stdio::null()) // non-TTY: never an interactive terminal
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    match settings_content {
        Some(content) => {
            let settings_path = home.path().join("settings.json");
            std::fs::write(&settings_path, content).expect("write settings fixture");
            cmd.env("OMMD_SETTINGS_FILE", &settings_path);
        }
        None => {
            cmd.env_remove("OMMD_SETTINGS_FILE");
        }
    }
    if let Some(p) = prompts {
        cmd.arg("--permission-prompts").arg(p);
    }
    let child = cmd.spawn().expect("spawn ommd");
    let home_path = home.path().to_path_buf();
    let work_path = work.path().to_path_buf();
    (
        Fixture {
            requests,
            _home: home,
            _work: work,
            _memory: memory,
            home: home_path,
            work: work_path,
        },
        child,
    )
}

fn wait_with_deadline(child: &mut std::process::Child) -> std::process::ExitStatus {
    let start = Instant::now();
    loop {
        match child.try_wait().expect("try_wait failed") {
            Some(status) => return status,
            None => {
                if start.elapsed() >= DEADLINE {
                    let _ = child.kill();
                    let _ = child.wait();
                    panic!("ommd did not exit within {DEADLINE:?}");
                }
                std::thread::sleep(Duration::from_millis(50));
            }
        }
    }
}

fn read_to_string(pipe: Option<impl Read>) -> String {
    let mut buf = String::new();
    if let Some(mut p) = pipe {
        let _ = p.read_to_string(&mut buf);
    }
    buf
}

fn captured_bodies(requests: &Arc<Mutex<Vec<String>>>) -> Vec<String> {
    requests.lock().unwrap().clone()
}

#[test]
fn ac153_02_deny_rule_blocks_bash_and_reports_rule() {
    let _marker_dir = isolated_dir("ac153-02-marker");
    let marker = _marker_dir.path().join("marker.txt");
    let marker_str = marker.to_str().unwrap().to_string();
    let settings = r#"{"permissions": {"deny": ["Bash(touch *)"]}}"#;
    let script = vec![
        tool_use_response(
            "toolu_1",
            "bash",
            serde_json::json!({"command": format!("touch {marker_str}")}),
        ),
        text_response("MODEL-FINAL"),
    ];
    let (fx, mut child) = fixture("ac15302", Some(settings), None, script);
    let status = wait_with_deadline(&mut child);
    let stderr = read_to_string(child.stderr.take());
    let stdout = read_to_string(child.stdout.take());

    assert!(
        status.success(),
        "expected exit 0, got {status:?}; stderr: {stderr}"
    );
    assert!(
        !marker.exists(),
        "deny rule must block the tool call; marker was created at {marker_str}"
    );
    let bodies = captured_bodies(&fx.requests);
    assert!(
        bodies.len() >= 2,
        "expected at least 2 model requests, got {}",
        bodies.len()
    );
    let second = &bodies[1];
    assert!(
        second.contains("denied by settings"),
        "tool_result must carry the deny verdict; got: {second}"
    );
    assert!(
        second.contains("Bash(touch *)"),
        "tool_result must name the deny rule; got: {second}"
    );
    assert!(
        stdout.contains("MODEL-FINAL"),
        "loop must continue to final answer; got: {stdout:?}"
    );
    let _ = std::fs::remove_dir_all(&fx.home);
    let _ = std::fs::remove_dir_all(&fx.work);
}

#[test]
fn ac153_04_unparseable_settings_fail_closed_even_with_auto() {
    let _marker_dir = isolated_dir("ac153-04-marker");
    let marker = _marker_dir.path().join("marker.txt");
    let marker_str = marker.to_str().unwrap().to_string();
    // Truncated JSON: whole-file parse failure => fail-closed.
    let settings = r#"{"permissions": {"deny": ["#;
    let script = vec![
        tool_use_response(
            "toolu_1",
            "bash",
            serde_json::json!({"command": format!("touch {marker_str}")}),
        ),
        text_response("MODEL-FINAL"),
    ];
    let (fx, mut child) = fixture("ac15304", Some(settings), Some("auto"), script);
    let status = wait_with_deadline(&mut child);
    let stderr = read_to_string(child.stderr.take());
    let stdout = read_to_string(child.stdout.take());

    assert!(
        status.success(),
        "expected exit 0, got {status:?}; stderr: {stderr}"
    );
    assert!(
        !marker.exists(),
        "fail-closed must deny the tool call even under --permission-prompts auto; marker was created at {marker_str}"
    );
    let bodies = captured_bodies(&fx.requests);
    assert!(
        bodies.len() >= 2,
        "expected at least 2 model requests, got {}",
        bodies.len()
    );
    assert!(
        bodies[1].contains("fail-closed"),
        "tool_result must carry the fail-closed denial; got: {}",
        bodies[1]
    );
    assert!(
        stderr.contains("fail-closed"),
        "stderr must surface the fail-closed warning; got: {stderr:?}"
    );
    let _ = std::fs::remove_dir_all(&fx.home);
    let _ = std::fs::remove_dir_all(&fx.work);
}

#[test]
fn ac153_08_ask_rule_denies_in_print_mode_and_loop_continues() {
    let _marker_dir = isolated_dir("ac153-08-marker");
    let marker = _marker_dir.path().join("marker.txt");
    let marker_str = marker.to_str().unwrap().to_string();
    // ask 規則命中；--print 預設（D-006 起）為 deny prompts，且 ask 在非互動一律拒絕。
    let settings = r#"{"permissions":{"ask":["Bash(touch *)"]}}"#;
    let script = vec![
        tool_use_response(
            "toolu_1",
            "bash",
            serde_json::json!({"command": format!("touch {marker_str}")}),
        ),
        text_response("MODEL-FINAL"),
    ];
    let (fx, mut child) = fixture("ac15308", Some(settings), None, script);
    let status = wait_with_deadline(&mut child);
    let stderr = read_to_string(child.stderr.take());
    let stdout = read_to_string(child.stdout.take());

    assert!(
        status.success(),
        "expected exit 0, got {status:?}; stderr: {stderr}"
    );
    assert!(
        !marker.exists(),
        "ask rule must deny the call in non-interactive mode; marker was created at {marker_str}"
    );
    let bodies = captured_bodies(&fx.requests);
    assert!(
        bodies.len() >= 2,
        "expected at least 2 model requests, got {}",
        bodies.len()
    );
    assert!(
        bodies[1].contains("ask") && bodies[1].contains("Bash(touch *)"),
        "tool_result must name the ask rule; got: {}",
        bodies[1]
    );
    assert!(
        stdout.contains("MODEL-FINAL"),
        "loop must continue to final answer; got: {stdout:?}"
    );
    let _ = std::fs::remove_dir_all(&fx.home);
    let _ = std::fs::remove_dir_all(&fx.work);
}

#[test]
fn ac153_06_deny_prompts_refuses_and_continues() {
    let _marker_dir = isolated_dir("ac153-06deny-marker");
    let marker = _marker_dir.path().join("marker.txt");
    let marker_str = marker.to_str().unwrap().to_string();
    // No settings file: valid defaults; --permission-prompts deny.
    let script = vec![
        tool_use_response(
            "toolu_1",
            "bash",
            serde_json::json!({"command": format!("touch {marker_str}")}),
        ),
        text_response("MODEL-FINAL"),
    ];
    let (fx, mut child) = fixture("ac15306deny", None, Some("deny"), script);
    let status = wait_with_deadline(&mut child);
    let stderr = read_to_string(child.stderr.take());
    let stdout = read_to_string(child.stdout.take());

    assert!(
        status.success(),
        "expected exit 0, got {status:?}; stderr: {stderr}"
    );
    assert!(
        !marker.exists(),
        "--permission-prompts deny must refuse the tool call; marker was created at {marker_str}"
    );
    let bodies = captured_bodies(&fx.requests);
    assert!(
        bodies.len() >= 2,
        "expected at least 2 model requests, got {}",
        bodies.len()
    );
    assert!(
        bodies[1].contains("denied automatically"),
        "tool_result must carry the none denial; got: {}",
        bodies[1]
    );
    assert!(
        stderr.contains("--permission-prompts none"),
        "deprecated `deny` must print a deprecation naming `none`; got: {stderr:?}"
    );
    assert!(
        stdout.contains("MODEL-FINAL"),
        "loop must continue to final answer; got: {stdout:?}"
    );
    let _ = std::fs::remove_dir_all(&fx.home);
    let _ = std::fs::remove_dir_all(&fx.work);
}

#[test]
fn ac153_06_user_prompts_non_tty_fails_fast() {
    let _marker_dir = isolated_dir("ac153-06-marker");
    let marker = _marker_dir.path().join("marker.txt");
    let marker_str = marker.to_str().unwrap().to_string();
    // No settings file: valid defaults, permissions not fail-closed.
    let script = vec![
        tool_use_response(
            "toolu_1",
            "bash",
            serde_json::json!({"command": format!("touch {marker_str}")}),
        ),
        text_response("MODEL-FINAL"),
    ];
    let (fx, mut child) = fixture("ac15306", None, Some("user"), script);
    // --print + host (via deprecated `user`) without a prompt tool → refuse immediately.
    let status = wait_with_deadline(&mut child);
    let stderr = read_to_string(child.stderr.take());
    let stdout = read_to_string(child.stdout.take());

    assert!(
        status.success(),
        "expected exit 0, got {status:?}; stderr: {stderr}"
    );
    assert!(
        !marker.exists(),
        "fail-fast must deny the tool call; marker was created at {marker_str}"
    );
    assert!(
        stderr.contains("deprecated") && stderr.contains("host"),
        "deprecated `user` must print a deprecation naming `host`; got: {stderr:?}"
    );
    let bodies = captured_bodies(&fx.requests);
    assert!(
        bodies.len() >= 2 && bodies[1].contains("needs approval"),
        "tool_result must carry the host-without-handler denial; got: {bodies:?}"
    );
    assert!(
        stdout.contains("MODEL-FINAL"),
        "loop must continue to final answer; got: {stdout:?}"
    );
    let _ = std::fs::remove_dir_all(&fx.home);
    let _ = std::fs::remove_dir_all(&fx.work);
}

/// D-006: bare `--print` (no `--permission-prompts`) defaults to deny —
/// the tool call is refused, the refusal is explicit in the tool_result and
/// on stderr, and the loop continues to a final answer.
#[test]
fn d006_print_without_flag_defaults_to_deny() {
    let _marker_dir = isolated_dir("d006-default-marker");
    let marker = _marker_dir.path().join("marker.txt");
    let marker_str = marker.to_str().unwrap().to_string();
    let script = vec![
        tool_use_response(
            "toolu_d006a",
            "bash",
            serde_json::json!({"command": format!("touch {marker_str}")}),
        ),
        text_response("MODEL-FINAL"),
    ];
    // No settings file, NO --permission-prompts flag.
    let (fx, mut child) = fixture("d006default", None, None, script);
    let status = wait_with_deadline(&mut child);
    let stderr = read_to_string(child.stderr.take());
    let stdout = read_to_string(child.stdout.take());

    assert!(
        status.success(),
        "expected exit 0, got {status:?}; stderr: {stderr}"
    );
    assert!(
        !marker.exists(),
        "deny-by-default must block the tool call; marker was created at {marker_str}"
    );
    assert!(
        !stderr.contains("--permission-prompts"),
        "default host must not print a --permission-prompts deprecation; got: {stderr:?}"
    );
    let bodies = captured_bodies(&fx.requests);
    assert!(
        bodies.len() >= 2,
        "expected at least 2 model requests, got {}",
        bodies.len()
    );
    assert!(
        bodies[1].contains("needs approval"),
        "tool_result must carry the host-without-handler denial; got: {}",
        bodies[1]
    );
    assert!(
        stdout.contains("MODEL-FINAL"),
        "loop must continue to final answer; got: {stdout:?}"
    );
    let _ = std::fs::remove_dir_all(&fx.home);
    let _ = std::fs::remove_dir_all(&fx.work);
}

/// D-006: `--permission-prompts auto` remains an explicit opt-in — the tool
/// call runs even though no settings file exists.
#[test]
fn d006_print_with_auto_opt_in_allows_tool() {
    let _marker_dir = isolated_dir("d006-auto-marker");
    let marker = _marker_dir.path().join("marker.txt");
    let marker_str = marker.to_str().unwrap().to_string();
    let script = vec![
        tool_use_response(
            "toolu_d006b",
            "bash",
            serde_json::json!({"command": format!("touch {marker_str}")}),
        ),
        text_response("MODEL-FINAL"),
    ];
    let (fx, mut child) = fixture("d006auto", None, Some("auto"), script);
    let status = wait_with_deadline(&mut child);
    let stderr = read_to_string(child.stderr.take());
    let stdout = read_to_string(child.stdout.take());

    assert!(
        status.success(),
        "expected exit 0, got {status:?}; stderr: {stderr}"
    );
    assert!(
        marker.exists(),
        "--permission-prompts auto opt-in must allow the tool call; marker missing at {marker_str}"
    );
    assert!(
        !stderr.contains("tool calls denied by default"),
        "explicit opt-in must not print the deny-default note; got: {stderr:?}"
    );
    let bodies = captured_bodies(&fx.requests);
    assert!(
        bodies.len() >= 2,
        "expected at least 2 model requests, got {}",
        bodies.len()
    );
    assert!(
        stdout.contains("MODEL-FINAL"),
        "loop must continue to final answer; got: {stdout:?}"
    );
    let _ = std::fs::remove_dir_all(&fx.home);
    let _ = std::fs::remove_dir_all(&fx.work);
}
