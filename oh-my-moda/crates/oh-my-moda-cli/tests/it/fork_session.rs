//! SA-081 / REQ-061: `--fork-session` integration tests (AC-061-01 / AC-061-02 / AC-061-03).
//!
//! All traffic goes to a scripted mock Anthropic Messages API on 127.0.0.1;
//! tests never touch a real endpoint, real credentials, or the real HOME.
//! Each test uses its own isolated HOME, OMMD_SESSIONS_DIR and cwd.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use tempfile::TempDir;

const BIN: &str = env!("CARGO_BIN_EXE_ommd");

fn isolated_dir(tag: &str) -> TempDir {
    tempfile::Builder::new()
        .prefix(&format!("ommd-fork-{tag}-"))
        .tempdir()
        .expect("create isolated dir")
}

struct Fixture {
    _base: TempDir,
    home: PathBuf,
    sessions: PathBuf,
    cwd: PathBuf,
}

fn fixture(tag: &str) -> Fixture {
    let base = isolated_dir(tag);
    let home = base.path().join("home");
    let sessions = base.path().join("sessions");
    let cwd = base.path().join("cwd");
    std::fs::create_dir_all(&home).unwrap();
    std::fs::create_dir_all(&sessions).unwrap();
    std::fs::create_dir_all(&cwd).unwrap();
    Fixture { _base: base, home, sessions, cwd }
}

fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

/// Scripted mock: answers requests in order, captures request bodies.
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

fn base_command(fx: &Fixture, base_url: &str) -> Command {
    let mut cmd = Command::new(BIN);
    cmd.env("HOME", &fx.home)
        .env("OMMD_SESSIONS_DIR", &fx.sessions)
        .env("OMMD_BASE_URL", base_url)
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_MODEL", "moda") // D-064: no implicit default model
        .env_remove("OMMD_API_KEY")
        .env_remove("MODA_API_KEY")
        .env_remove("OMMD_SETTINGS_FILE")
        .env_remove("OMMD_HISTORY_BUDGET")
        .env_remove("OMMD_DEBUG")
        .current_dir(&fx.cwd)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    cmd
}

fn session_records(dir: &Path) -> Vec<serde_json::Value> {
    let mut out = Vec::new();
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.extension().map(|e| e == "json").unwrap_or(false) {
                if let Ok(raw) = std::fs::read_to_string(&p) {
                    if let Ok(v) = serde_json::from_str::<serde_json::Value>(&raw) {
                        out.push(v);
                    }
                }
            }
        }
    }
    out
}

/// AC-061-01: resume + --fork-session creates a new session ID whose history
/// contains the original session's turns plus the new prompt; the original
/// session id still exists afterwards.
#[test]
fn fork_session_creates_new_id_with_copied_history() {
    let fx = fixture("fork-ac1");
    let id = "123e4567-e89b-12d3-a456-426655440050";

    // Seed the original session with "prompt A".
    let (port1, _r1) = start_scripted_mock(vec![text_response("REPLY_A")]);
    let out1 = base_command(&fx, &format!("http://127.0.0.1:{port1}"))
        .args(["--session-id", id, "--print", "prompt A"])
        .output()
        .expect("spawn seed");
    assert!(
        out1.status.success(),
        "seed failed: {}",
        String::from_utf8_lossy(&out1.stderr)
    );

    // Fork the original session: --resume <id> --fork-session --print "prompt B".
    let (port2, _r2) = start_scripted_mock(vec![text_response("REPLY_B")]);
    let out2 = base_command(&fx, &format!("http://127.0.0.1:{port2}"))
        .args(["--resume", id, "--fork-session", "--print", "prompt B"])
        .output()
        .expect("spawn fork");
    let stderr2 = String::from_utf8_lossy(&out2.stderr);
    assert!(
        out2.status.success(),
        "fork failed: exit {:?}; stderr: {stderr2}",
        out2.status.code()
    );
    assert!(
        stderr2.contains(&format!("Forked session: {id} ->")),
        "expected fork notice; stderr: {stderr2}"
    );

    // Both the original id and a new id now exist in the session store.
    let records = session_records(&fx.sessions);
    assert_eq!(
        records.len(),
        2,
        "expected original + forked session records, got: {records:?}"
    );
    let new_id = records
        .iter()
        .find(|r| r["id"].as_str() != Some(id))
        .map(|r| r["id"].as_str().unwrap().to_string())
        .expect("expected a second session record distinct from the original");

    // The forked session's history contains the original turn (A) and the new turn (B).
    let history = fx.sessions.join(format!("{new_id}.messages.jsonl"));
    let raw = std::fs::read_to_string(&history).expect("forked history file must exist");
    assert!(
        raw.contains("prompt A"),
        "forked history must contain original turn: {raw}"
    );
    assert!(
        raw.contains("prompt B"),
        "forked history must contain new turn: {raw}"
    );
}

/// AC-061-02: after forking, resuming the original session still yields the
/// original history only; the forked turn never lands in the original session.
#[test]
fn fork_session_keeps_original_session_unmodified() {
    let fx = fixture("fork-ac2");
    let id = "123e4567-e89b-12d3-a456-426655440051";

    let (port1, _r1) = start_scripted_mock(vec![text_response("REPLY_A")]);
    let out1 = base_command(&fx, &format!("http://127.0.0.1:{port1}"))
        .args(["--session-id", id, "--print", "prompt A"])
        .output()
        .expect("spawn seed");
    assert!(out1.status.success());

    let (port2, _r2) = start_scripted_mock(vec![text_response("REPLY_B")]);
    let out2 = base_command(&fx, &format!("http://127.0.0.1:{port2}"))
        .args(["--resume", id, "--fork-session", "--print", "prompt B"])
        .output()
        .expect("spawn fork");
    assert!(out2.status.success());

    // Resume the original session again: its history must not contain "prompt B".
    let (port3, _r3) = start_scripted_mock(vec![text_response("REPLY_AGAIN")]);
    let out3 = base_command(&fx, &format!("http://127.0.0.1:{port3}"))
        .args(["--resume", id, "--print", "again"])
        .output()
        .expect("spawn resume original");
    let stderr3 = String::from_utf8_lossy(&out3.stderr);
    assert!(
        out3.status.success(),
        "resume original failed: exit {:?}; stderr: {stderr3}",
        out3.status.code()
    );
    assert!(
        stderr3.contains(&format!("Session: {id} (loaded)")),
        "original session must be loadable by id; stderr: {stderr3}"
    );

    let history = fx.sessions.join(format!("{id}.messages.jsonl"));
    let raw = std::fs::read_to_string(&history).expect("original history file must exist");
    assert!(
        raw.contains("prompt A"),
        "original history must keep its own turn: {raw}"
    );
    assert!(
        !raw.contains("prompt B"),
        "original history must not contain the forked turn: {raw}"
    );
}

/// AC-061-03: `--fork-session` without `--resume`/`--continue` reports a
/// warning and does not fork (exit code follows the original command semantics).
#[test]
fn fork_session_without_resume_warns_and_does_not_fork() {
    let fx = fixture("fork-ac3");
    let (port, _reqs) = start_scripted_mock(vec![text_response("REPLY_TEST")]);
    let out = base_command(&fx, &format!("http://127.0.0.1:{port}"))
        .args(["--fork-session", "--print", "test"])
        .output()
        .expect("spawn ommd");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        out.status.success(),
        "exit {:?}; stderr: {stderr}",
        out.status.code()
    );
    assert!(
        stderr.contains("Warning: --fork-session has no effect without --resume or --continue"),
        "expected warning; stderr: {stderr}"
    );
}

/// C：--fork-session 後新會話紀錄沿用原會話的代理。
#[test]
fn fork_session_carries_agent() {
    let fx = fixture("fork-agent");
    let id = "123e4567-e89b-12d3-a456-426655440060";

    // 建立會話並套用代理 reviewer（model="claude-opus-5"）。
    let agents = r#"{"reviewer":{"description":"Reviews code","prompt":"REVIEW-P","tools":["Read"],"model":"claude-opus-5"}}"#;
    let (port1, _r1) = start_scripted_mock(vec![text_response("REPLY_A")]);
    let out1 = base_command(&fx, &format!("http://127.0.0.1:{port1}"))
        .args([
            "--session-id", id, "--print", "prompt A",
            "--agents", agents, "--agent", "reviewer",
        ])
        .output()
        .expect("spawn seed with agent");
    assert!(
        out1.status.success(),
        "seed with agent failed: {}",
        String::from_utf8_lossy(&out1.stderr)
    );

    // Fork：新會話紀錄應沿用 reviewer。
    let (port2, _r2) = start_scripted_mock(vec![text_response("REPLY_B")]);
    let out2 = base_command(&fx, &format!("http://127.0.0.1:{port2}"))
        .args(["--resume", id, "--fork-session", "--print", "prompt B"])
        .output()
        .expect("spawn fork");
    assert!(
        out2.status.success(),
        "fork failed: exit {:?}; stderr: {}",
        out2.status.code(),
        String::from_utf8_lossy(&out2.stderr)
    );

    // 檢查分叉後的新紀錄含 agent。
    let records = session_records(&fx.sessions);
    let forked = records
        .iter()
        .find(|r| r["id"].as_str() != Some(id))
        .expect("expected a second session record");
    assert_eq!(
        forked["agent"].as_str(),
        Some("reviewer"),
        "forked session should carry agent: {forked:?}"
    );
    assert_eq!(
        forked["agent_model"].as_str(),
        Some("claude-opus-5"),
        "forked session should carry agent_model: {forked:?}"
    );
}
