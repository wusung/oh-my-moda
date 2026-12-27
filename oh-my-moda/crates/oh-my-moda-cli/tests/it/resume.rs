//! SA-010 (REQ-010 / FR-010-07..14): session resume, `--continue`, `--resume`,
//! history injection and budget truncation.
//!
//! All traffic goes to a scripted mock Anthropic Messages API on 127.0.0.1;
//! tests never touch a real endpoint, real credentials, or the real HOME.
//! Each test uses its own isolated HOME, OMMD_SESSIONS_DIR and cwd.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use tempfile::TempDir;
use std::sync::{Arc, Mutex};

const BIN: &str = env!("CARGO_BIN_EXE_ommd");

fn isolated_dir(tag: &str) -> TempDir {
    tempfile::Builder::new()
        .prefix(&format!("ommd-sa010-{tag}-"))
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
        .env("OMMD_TRUST_WORKSPACE", "1")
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

fn captured_bodies(requests: &Arc<Mutex<Vec<String>>>) -> Vec<serde_json::Value> {
    requests
        .lock()
        .unwrap()
        .iter()
        .map(|b| serde_json::from_str(b).expect("request body must be JSON"))
        .collect()
}

fn message_texts(body: &serde_json::Value) -> Vec<String> {
    body["messages"]
        .as_array()
        .expect("messages array")
        .iter()
        .flat_map(|m| {
            m["content"]
                .as_array()
                .cloned()
                .unwrap_or_default()
                .into_iter()
        })
        .filter_map(|b| b["text"].as_str().map(|s| s.to_string()))
        .collect()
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

fn tool_use_ids(body: &serde_json::Value) -> Vec<String> {
    let mut ids = Vec::new();
    for m in body["messages"].as_array().expect("messages array") {
        if let Some(blocks) = m["content"].as_array() {
            for b in blocks {
                if b["type"].as_str() == Some("tool_use") {
                    ids.push(b["id"].as_str().unwrap_or("").to_string());
                }
            }
        }
    }
    ids
}

fn tool_result_ids(body: &serde_json::Value) -> Vec<String> {
    let mut ids = Vec::new();
    for m in body["messages"].as_array().expect("messages array") {
        if let Some(blocks) = m["content"].as_array() {
            for b in blocks {
                if b["type"].as_str() == Some("tool_result") {
                    ids.push(b["tool_use_id"].as_str().unwrap_or("").to_string());
                }
            }
        }
    }
    ids
}

/// AC-010 (FR-010-14): a fresh `--print` run persists a session record and a
/// history file containing the user prompt and the assistant reply.
#[test]
fn print_run_creates_session_and_history_file() {
    let fx = fixture("create");
    let (port, _reqs) = start_scripted_mock(vec![text_response("MOCKREPLY_CREATE")]);
    let out = base_command(&fx, &format!("http://127.0.0.1:{port}"))
        .args(["--print", "hello session world"])
        .output()
        .expect("spawn ommd");
    assert!(
        out.status.success(),
        "exit: {:?}; stderr: {}",
        out.status.code(),
        String::from_utf8_lossy(&out.stderr)
    );

    let records = session_records(&fx.sessions);
    assert_eq!(records.len(), 1, "expected exactly one session record");
    let id = records[0]["id"].as_str().expect("record id").to_string();
    let history = fx.sessions.join(format!("{id}.messages.jsonl"));
    let raw = std::fs::read_to_string(&history).expect("history file must exist");
    assert!(
        raw.contains("hello session world"),
        "history must contain user prompt: {raw}"
    );
    assert!(
        raw.contains("MOCKREPLY_CREATE"),
        "history must contain assistant reply: {raw}"
    );
    // cwd is recorded for --continue scoping.
    assert_eq!(
        records[0]["cwd"].as_str().unwrap(),
        fx.cwd.to_str().unwrap()
    );
}

/// AC-010 (FR-010-07): `--continue` loads the latest session for this cwd and
/// injects its history before the current prompt; mock captures prove it.
#[test]
fn continue_injects_prior_history() {
    let fx = fixture("continue");
    let (port1, _r1) = start_scripted_mock(vec![text_response("FIRST_ANSWER")]);
    let out1 = base_command(&fx, &format!("http://127.0.0.1:{port1}"))
        .args(["--print", "first question alpha"])
        .output()
        .expect("spawn first");
    assert!(out1.status.success());

    let (port2, req2) = start_scripted_mock(vec![text_response("SECOND_ANSWER")]);
    let out2 = base_command(&fx, &format!("http://127.0.0.1:{port2}"))
        .args(["--continue", "--print", "second question beta"])
        .output()
        .expect("spawn second");
    let stderr2 = String::from_utf8_lossy(&out2.stderr);
    assert!(
        out2.status.success(),
        "exit: {:?}; stderr: {stderr2}",
        out2.status.code()
    );
    assert!(
        stderr2.contains("(loaded)"),
        "expected loaded note, got: {stderr2}"
    );

    let bodies = captured_bodies(&req2);
    assert_eq!(bodies.len(), 1);
    let texts = message_texts(&bodies[0]);
    let joined = texts.join("\n---\n");
    let pos_hist_user = joined
        .find("first question alpha")
        .expect("history user message must be injected");
    let pos_current = joined
        .find("second question beta")
        .expect("current prompt must be present");
    assert!(
        pos_hist_user < pos_current,
        "history must come before the current prompt"
    );
    assert!(
        joined.contains("FIRST_ANSWER"),
        "history must include prior assistant reply: {joined}"
    );
}

/// FR-010-10: `--continue` with no prior session and `--print` exits 1 with a clear error.
#[test]
fn continue_without_prior_session_exits_1() {
    let fx = fixture("continue-empty");
    let (port, _reqs) = start_scripted_mock(vec![text_response("unused")]);
    let out = base_command(&fx, &format!("http://127.0.0.1:{port}"))
        .args(["--continue", "--print", "hi"])
        .output()
        .expect("spawn ommd");
    assert_eq!(out.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("no recent session to continue"),
        "stderr: {stderr}"
    );
}

/// FR-010-10: `--continue` only considers sessions created in the same cwd.
#[test]
fn continue_is_scoped_to_cwd() {
    let fx = fixture("continue-cwd");
    // Create a session in cwd A.
    let cwd_b = fx.cwd.join("other");
    std::fs::create_dir_all(&cwd_b).unwrap();

    let (port_a, _ra) = start_scripted_mock(vec![text_response("ANSWER_A")]);
    let out_a = base_command(&fx, &format!("http://127.0.0.1:{port_a}"))
        .args(["--print", "session-from-A"])
        .output()
        .expect("spawn A");
    assert!(out_a.status.success());

    // From cwd B there is nothing to continue.
    let mut cmd_b = base_command(&fx, "http://127.0.0.1:1"); // port unused; mock never reached
    cmd_b.current_dir(&cwd_b);
    let (port_b, _rb) = start_scripted_mock(vec![text_response("unreachable")]);
    cmd_b.env("OMMD_BASE_URL", format!("http://127.0.0.1:{port_b}"));
    let out_b = cmd_b
        .args(["--continue", "--print", "hi"])
        .output()
        .expect("spawn B");
    assert_eq!(out_b.status.code(), Some(1));
    let stderr_b = String::from_utf8_lossy(&out_b.stderr);
    assert!(
        stderr_b.contains("no recent session to continue"),
        "stderr: {stderr_b}"
    );
}

/// FR-010-10: `--continue` picks the most recently used session for this cwd,
/// not the one created most recently.
#[test]
fn continue_prefers_most_recently_used() {
    let fx = fixture("continue-mru");
    let (port1, _r1) = start_scripted_mock(vec![text_response("A1")]);
    let out1 = base_command(&fx, &format!("http://127.0.0.1:{port1}"))
        .args(["--print", "first session prompt"])
        .output()
        .expect("spawn A");
    assert!(out1.status.success());
    // Snapshot which session id run A created before run B exists.
    let records_a = session_records(&fx.sessions);
    assert_eq!(records_a.len(), 1);
    let id_a = records_a[0]["id"].as_str().unwrap().to_string();

    let (port2, _r2) = start_scripted_mock(vec![text_response("B1")]);
    let out2 = base_command(&fx, &format!("http://127.0.0.1:{port2}"))
        .args(["--print", "second session prompt"])
        .output()
        .expect("spawn B");
    assert!(out2.status.success());

    // Force the *first-created* session (A) to be the most recently used one.
    let path_a = fx.sessions.join(format!("{id_a}.json"));
    let raw = std::fs::read_to_string(&path_a).unwrap();
    let mut rec_a: serde_json::Value = serde_json::from_str(&raw).unwrap();
    let far_future = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs()
        + 10_000;
    rec_a["last_used_unix"] = serde_json::json!(far_future);
    std::fs::write(&path_a, serde_json::to_string_pretty(&rec_a).unwrap()).unwrap();
    let expected_id = id_a;

    let (port3, req3) = start_scripted_mock(vec![text_response("A2")]);
    let out3 = base_command(&fx, &format!("http://127.0.0.1:{port3}"))
        .args(["--continue", "--print", "third prompt"])
        .output()
        .expect("spawn C");
    let stderr3 = String::from_utf8_lossy(&out3.stderr);
    assert!(
        out3.status.success(),
        "exit: {:?}; stderr: {stderr3}",
        out3.status.code()
    );
    assert!(
        stderr3.contains(&format!("Session: {expected_id} (loaded)")),
        "expected the hand-aged session to be picked; stderr: {stderr3}"
    );
    let bodies = captured_bodies(&req3);
    let joined = message_texts(&bodies[0]).join("\n---\n");
    assert!(
        joined.contains("first session prompt"),
        "expected first session's history: {joined}"
    );
}

/// FR-010-11/12: `--resume <id>` loads that session; unknown id exits 1.
#[test]
fn resume_by_id() {
    let fx = fixture("resume-id");
    let id = "123e4567-e89b-12d3-a456-426655440010";
    let (port1, _r1) = start_scripted_mock(vec![text_response("RESUME_SOURCE")]);
    let out1 = base_command(&fx, &format!("http://127.0.0.1:{port1}"))
        .args(["--session-id", id, "--print", "seed the named session"])
        .output()
        .expect("spawn seed");
    assert!(out1.status.success());

    // Known id: loads with history injected.
    let (port2, req2) = start_scripted_mock(vec![text_response("RESUMED")]);
    let out2 = base_command(&fx, &format!("http://127.0.0.1:{port2}"))
        .args(["--resume", id, "--print", "after resume"])
        .output()
        .expect("spawn resume");
    let stderr2 = String::from_utf8_lossy(&out2.stderr);
    assert!(
        out2.status.success(),
        "exit: {:?}; stderr: {stderr2}",
        out2.status.code()
    );
    assert!(
        stderr2.contains(&format!("Session: {id} (loaded)")),
        "stderr: {stderr2}"
    );
    let joined = message_texts(&captured_bodies(&req2)[0]).join("\n---\n");
    assert!(
        joined.contains("seed the named session"),
        "history must be injected: {joined}"
    );

    // Unknown id: exit 1, "session not found".
    let (port3, _r3) = start_scripted_mock(vec![text_response("unused")]);
    let out3 = base_command(&fx, &format!("http://127.0.0.1:{port3}"))
        .args([
            "--resume",
            "123e4567-e89b-12d3-a456-426655440099",
            "--print",
            "hi",
        ])
        .output()
        .expect("spawn unknown");
    assert_eq!(out3.status.code(), Some(1));
    let stderr3 = String::from_utf8_lossy(&out3.stderr);
    assert!(stderr3.contains("session not found"), "stderr: {stderr3}");
}

/// FR-010-13 / PM ruling 4: `--resume <name>` — unique hit loads,
/// multiple hits exit 2 with candidates, zero hits (not a UUID, no such name)
/// exit 2 as a format error (REQ-010 AC-010-02, D-022).
#[test]
fn resume_by_name() {
    let fx = fixture("resume-name");
    let mk = |uuid: &str, name: &str, port: u16, tag: &str| {
        let out = base_command(&fx, &format!("http://127.0.0.1:{port}"))
            .args([
                "--session-id",
                uuid,
                "--name",
                name,
                "--print",
                &format!("seed {tag}"),
            ])
            .output()
            .expect("spawn seed");
        assert!(
            out.status.success(),
            "seed {tag} failed: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    };
    let id_a = "123e4567-e89b-12d3-a456-426655440021";
    let id_b = "123e4567-e89b-12d3-a456-426655440022";
    let (p1, _r1) = start_scripted_mock(vec![text_response("A")]);
    mk(id_a, "alphawork", p1, "a");
    let (p2, _r2) = start_scripted_mock(vec![text_response("B")]);
    mk(id_b, "betawork", p2, "b");

    // Unique hit.
    let (p3, req3) = start_scripted_mock(vec![text_response("BETA_RESUMED")]);
    let out = base_command(&fx, &format!("http://127.0.0.1:{p3}"))
        .args(["--resume", "betawork", "--print", "continue beta"])
        .output()
        .expect("spawn resume name");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        out.status.success(),
        "exit: {:?}; stderr: {stderr}",
        out.status.code()
    );
    assert!(
        stderr.contains(&format!("Session: {id_b} (loaded)")),
        "stderr: {stderr}"
    );
    let joined = message_texts(&captured_bodies(&req3)[0]).join("\n---\n");
    assert!(
        joined.contains("seed b"),
        "history must be injected: {joined}"
    );

    // Ambiguous: add a second session named "alphawork".
    let id_c = "123e4567-e89b-12d3-a456-426655440023";
    let (p4, _r4) = start_scripted_mock(vec![text_response("C")]);
    mk(id_c, "alphawork", p4, "c");
    let (p5, _r5) = start_scripted_mock(vec![text_response("unused")]);
    let out_amb = base_command(&fx, &format!("http://127.0.0.1:{p5}"))
        .args(["--resume", "alphawork", "--print", "hi"])
        .output()
        .expect("spawn ambiguous");
    assert_eq!(out_amb.status.code(), Some(2));
    let stderr_amb = String::from_utf8_lossy(&out_amb.stderr);
    assert!(
        stderr_amb.contains("multiple sessions named 'alphawork'"),
        "stderr: {stderr_amb}"
    );
    assert!(
        stderr_amb.contains(id_a) && stderr_amb.contains(id_c),
        "candidates listed: {stderr_amb}"
    );

    // Zero hits.
    let (p6, _r6) = start_scripted_mock(vec![text_response("unused")]);
    let out_none = base_command(&fx, &format!("http://127.0.0.1:{p6}"))
        .args(["--resume", "no-such-name", "--print", "hi"])
        .output()
        .expect("spawn none");
    assert_eq!(out_none.status.code(), Some(2));
    let stderr_none = String::from_utf8_lossy(&out_none.stderr);
    assert!(
        stderr_none.contains("invalid session id format"),
        "stderr: {stderr_none}"
    );
}

/// Bare `--resume` in non-interactive mode (piped stdin / --print) exits 2.
#[test]
fn bare_resume_non_interactive_exits_2() {
    let fx = fixture("resume-bare");
    // With --print
    let (port, _reqs) = start_scripted_mock(vec![text_response("unused")]);
    let out = base_command(&fx, &format!("http://127.0.0.1:{port}"))
        .args(["--resume", "--print", "hi"])
        .output()
        .expect("spawn bare resume with --print");
    assert_eq!(out.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("--resume requires a session id or name"),
        "stderr: {stderr}"
    );

    // Without --print, stdin is piped (not a tty) -> also exit 2.
    let (port2, _reqs2) = start_scripted_mock(vec![text_response("unused")]);
    let mut cmd = base_command(&fx, &format!("http://127.0.0.1:{port2}"));
    cmd.stdin(Stdio::piped());
    let out2 = cmd.arg("--resume").output().expect("spawn bare resume");
    assert_eq!(out2.status.code(), Some(2));
}

/// `--continue` and `--resume` cannot be combined.
#[test]
fn continue_and_resume_together_exits_2() {
    let fx = fixture("cont-resume");
    let (port, _reqs) = start_scripted_mock(vec![text_response("unused")]);
    let out = base_command(&fx, &format!("http://127.0.0.1:{port}"))
        .args(["--continue", "--resume", "some-id", "--print", "hi"])
        .output()
        .expect("spawn conflict");
    assert_eq!(out.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("--continue and --resume cannot be used together"),
        "stderr: {stderr}"
    );
}

/// FR-010-10 / PM ruling 8: `--session-id` wins over `--continue`, with a stderr note.
#[test]
fn session_id_beats_continue() {
    let fx = fixture("precedence");
    let id = "123e4567-e89b-12d3-a456-426655440030";
    let (port1, _r1) = start_scripted_mock(vec![text_response("SEED")]);
    let out1 = base_command(&fx, &format!("http://127.0.0.1:{port1}"))
        .args(["--session-id", id, "--print", "seed precedence"])
        .output()
        .expect("spawn seed");
    assert!(out1.status.success());

    let (port2, req2) = start_scripted_mock(vec![text_response("WINNER")]);
    let out2 = base_command(&fx, &format!("http://127.0.0.1:{port2}"))
        .args([
            "--session-id",
            id,
            "--continue",
            "--print",
            "after precedence",
        ])
        .output()
        .expect("spawn precedence");
    let stderr2 = String::from_utf8_lossy(&out2.stderr);
    assert!(
        out2.status.success(),
        "exit: {:?}; stderr: {stderr2}",
        out2.status.code()
    );
    assert!(
        stderr2.contains("--session-id takes precedence over --continue"),
        "stderr: {stderr2}"
    );
    assert!(
        stderr2.contains(&format!("Session: {id} (loaded)")),
        "stderr: {stderr2}"
    );
    let joined = message_texts(&captured_bodies(&req2)[0]).join("\n---\n");
    assert!(
        joined.contains("seed precedence"),
        "explicit --session-id session must be loaded: {joined}"
    );
}

/// `--no-session-persistence` writes no session record and no history file.
#[test]
fn no_session_persistence_writes_nothing() {
    let fx = fixture("nopersist");
    let (port, _reqs) = start_scripted_mock(vec![text_response("NOPERSIST_REPLY")]);
    let out = base_command(&fx, &format!("http://127.0.0.1:{port}"))
        .args(["--no-session-persistence", "--print", "ephemeral"])
        .output()
        .expect("spawn ommd");
    assert!(
        out.status.success(),
        "exit: {:?}; stderr: {}",
        out.status.code(),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        session_records(&fx.sessions).is_empty(),
        "no session record may be written"
    );
    let jsonl_count = std::fs::read_dir(&fx.sessions)
        .map(|rd| {
            rd.flatten()
                .filter(|e| e.file_name().to_string_lossy().ends_with(".jsonl"))
                .count()
        })
        .unwrap_or(0);
    assert_eq!(jsonl_count, 0, "no history file may be written");
}

/// REQ-176：手寫 record 的時間戳須在保留期內，否則啟動 sweep（cleanupPeriodDays）會刪掉它。
fn recent_unix() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs()
}

/// Helper: write a session record + history JSONL by hand so the test controls
/// exactly which turns exist (used for truncation scenarios).
fn write_session_with_history(fx: &Fixture, id: &str, entries: &[serde_json::Value], cwd: &str) {
    let now = recent_unix();
    let record = serde_json::json!({
        "id": id,
        "created_unix": now,
        "last_used_unix": now,
        "runs": 1,
        "pr": null,
        "name": null,
        "cwd": cwd,
    });
    std::fs::write(
        fx.sessions.join(format!("{id}.json")),
        serde_json::to_string_pretty(&record).unwrap(),
    )
    .unwrap();
    let mut history = String::new();
    for e in entries {
        history.push_str(&serde_json::to_string(e).unwrap());
        history.push('\n');
    }
    std::fs::write(fx.sessions.join(format!("{id}.messages.jsonl")), history).unwrap();
}

fn sample_history_entries() -> Vec<serde_json::Value> {
    let big = "BIGTURN1 ".repeat(400); // ~900 tokens, far above the tiny budget used below
    vec![
        serde_json::json!({"type": "user", "text": big}),
        serde_json::json!({"type": "assistant", "text": "TURN1_REPLY_MARKER"}),
        serde_json::json!({"type": "user", "text": "TOOLB_USER"}),
        serde_json::json!({
            "type": "assistant",
            "text": "",
            "tool_calls": [{"id": "call_B", "name": "Bash", "arguments": {"command": "ls"}}]
        }),
        serde_json::json!({"type": "tool_result", "tool_call_id": "call_B", "content": "TOOLB_RESULT"}),
        serde_json::json!({"type": "assistant", "text": "TOOLB_REPLY"}),
        serde_json::json!({"type": "user", "text": "KEEPC_USER"}),
        serde_json::json!({"type": "assistant", "text": "KEEPC_REPLY"}),
    ]
}

/// FR-010-08/09: with a tiny budget the oldest turns are dropped whole;
/// the tool_use/tool_result pair is never split; a truncation marker is injected.
#[test]
fn budget_truncates_oldest_turns_and_keeps_tool_pairs() {
    let fx = fixture("budget");
    let id = "123e4567-e89b-12d3-a456-426655440040";
    let cwd = fx.cwd.to_str().unwrap().to_string();
    write_session_with_history(&fx, id, &sample_history_entries(), &cwd);

    // Budget large enough for turn 2 (tool pair) + turn 3 but not the ~900-token turn 1.
    let (port, reqs) = start_scripted_mock(vec![text_response("NEXT_DONE")]);
    let mut cmd = base_command(&fx, &format!("http://127.0.0.1:{port}"));
    cmd.env("OMMD_HISTORY_BUDGET", "120");
    let out = cmd
        .args(["--resume", id, "--print", "NEXT_PROMPT"])
        .output()
        .expect("spawn truncated resume");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        out.status.success(),
        "exit: {:?}; stderr: {stderr}",
        out.status.code()
    );

    let bodies = captured_bodies(&reqs);
    assert_eq!(bodies.len(), 1);
    let body = &bodies[0];
    let raw_body = serde_json::to_string(body).unwrap();
    let joined = message_texts(body).join("\n---\n");

    // Turn 1 dropped; turns 2 and 3 kept.
    assert!(
        !joined.contains("BIGTURN1"),
        "oldest turn must be dropped: {joined}"
    );
    assert!(
        !joined.contains("TURN1_REPLY_MARKER"),
        "oldest turn must be dropped: {joined}"
    );
    assert!(
        joined.contains("TOOLB_USER"),
        "tool turn must be kept: {joined}"
    );
    assert!(
        raw_body.contains("TOOLB_RESULT"),
        "tool result must be kept: {raw_body}"
    );
    assert!(
        joined.contains("KEEPC_USER"),
        "newest turn must be kept: {joined}"
    );
    assert!(
        joined.contains("NEXT_PROMPT"),
        "current prompt must be present: {joined}"
    );

    // Tool pairing intact: every tool_use has a tool_result and vice versa.
    let uses = tool_use_ids(body);
    let results = tool_result_ids(body);
    assert_eq!(
        uses,
        vec!["call_B".to_string()],
        "exactly the turn-2 tool_use survives"
    );
    assert_eq!(
        results,
        vec!["call_B".to_string()],
        "its tool_result survives too"
    );

    // Truncation marker rides along as a system-role message (NFR-010-06).
    let system = body["system"].as_str().unwrap_or("");
    assert!(
        system.contains("Earlier conversation truncated"),
        "marker must be a system message; system was: {system:?}"
    );

    // D-205：預算截斷時，stderr 須有提示（則數與 token 皆正確，並提示 OMMD_HISTORY_BUDGET）。
    assert!(
        stderr.contains("ommd: history:"),
        "stderr 應包含預算截斷提示，stderr was: {stderr}"
    );
    assert!(
        stderr.contains("earlier message(s)"),
        "stderr 應說明移除則數，stderr was: {stderr}"
    );
    assert!(
        stderr.contains("omitted to fit the history budget"),
        "stderr 應說明預算原因，stderr was: {stderr}"
    );
    assert!(
        stderr.contains("OMMD_HISTORY_BUDGET"),
        "stderr 應提示可用 OMMD_HISTORY_BUDGET 調高，stderr was: {stderr}"
    );
}

/// FR-010-08/09 with budget=1: only the newest turn survives and the marker is emitted.
#[test]
fn budget_one_keeps_only_newest_turn() {
    let fx = fixture("budget-min");
    let id = "123e4567-e89b-12d3-a456-426655440041";
    let cwd = fx.cwd.to_str().unwrap().to_string();
    write_session_with_history(&fx, id, &sample_history_entries(), &cwd);

    let (port, reqs) = start_scripted_mock(vec![text_response("NEXT_DONE")]);
    let mut cmd = base_command(&fx, &format!("http://127.0.0.1:{port}"));
    cmd.env("OMMD_HISTORY_BUDGET", "1");
    let out = cmd
        .args(["--resume", id, "--print", "NEXT_PROMPT"])
        .output()
        .expect("spawn truncated resume");
    assert!(
        out.status.success(),
        "exit: {:?}; stderr: {}",
        out.status.code(),
        String::from_utf8_lossy(&out.stderr)
    );

    let bodies = captured_bodies(&reqs);
    let body = &bodies[0];
    let joined = message_texts(body).join("\n---\n");
    assert!(
        joined.contains("KEEPC_USER"),
        "newest turn must survive: {joined}"
    );
    assert!(
        !joined.contains("TOOLB_USER"),
        "older tool turn must be dropped: {joined}"
    );
    assert!(
        !joined.contains("BIGTURN1"),
        "oldest turn must be dropped: {joined}"
    );
    assert!(
        tool_use_ids(body).is_empty(),
        "no tool_use may survive truncation to the newest turn"
    );
    assert!(
        tool_result_ids(body).is_empty(),
        "no orphan tool_result may remain"
    );
    let system = body["system"].as_str().unwrap_or("");
    assert!(
        system.contains("Earlier conversation truncated"),
        "marker must be a system message; system was: {system:?}"
    );
}

/// FR-010-08: `OMMD_HISTORY_BUDGET=0` means unlimited — everything is injected, no marker.
#[test]
fn budget_zero_means_unlimited() {
    let fx = fixture("budget-zero");
    let id = "123e4567-e89b-12d3-a456-426655440042";
    let cwd = fx.cwd.to_str().unwrap().to_string();
    write_session_with_history(&fx, id, &sample_history_entries(), &cwd);

    let (port, reqs) = start_scripted_mock(vec![text_response("NEXT_DONE")]);
    let mut cmd = base_command(&fx, &format!("http://127.0.0.1:{port}"));
    cmd.env("OMMD_HISTORY_BUDGET", "0");
    let out = cmd
        .args(["--resume", id, "--print", "NEXT_PROMPT"])
        .output()
        .expect("spawn unlimited resume");
    assert!(
        out.status.success(),
        "exit: {:?}; stderr: {}",
        out.status.code(),
        String::from_utf8_lossy(&out.stderr)
    );

    let bodies = captured_bodies(&reqs);
    let body = &bodies[0];
    let joined = message_texts(body).join("\n---\n");
    assert!(
        joined.contains("BIGTURN1"),
        "oldest turn must be kept with unlimited budget"
    );
    let raw_body = serde_json::to_string(body).unwrap();
    assert!(joined.contains("TOOLB_USER"));
    assert!(raw_body.contains("TOOLB_RESULT"));
    assert!(joined.contains("KEEPC_USER"));
    let system = body["system"].as_str().unwrap_or("");
    assert!(
        !system.contains("Earlier conversation truncated"),
        "no marker expected with unlimited budget"
    );
    // D-205：無截斷時 stderr 不應有預算截斷提示。
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        !stderr.contains("ommd: history:"),
        "no history notice expected when nothing truncated; stderr was: {stderr}"
    );
}

/// Invalid OMMD_HISTORY_BUDGET falls back to the default with a stderr warning.
#[test]
fn budget_invalid_value_warns_and_uses_default() {
    let fx = fixture("budget-invalid");
    let (port, _reqs) = start_scripted_mock(vec![text_response("OK")]);
    let mut cmd = base_command(&fx, &format!("http://127.0.0.1:{port}"));
    cmd.env("OMMD_HISTORY_BUDGET", "not-a-number");
    let out = cmd
        .args(["--print", "hello"])
        .output()
        .expect("spawn with bad budget");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        out.status.success(),
        "exit: {:?}; stderr: {stderr}",
        out.status.code()
    );
    assert!(
        stderr.contains("OMMD_HISTORY_BUDGET"),
        "expected budget warning; stderr: {stderr}"
    );
}

/// `--resume` on a record whose history file is missing must not crash: it
/// starts with an empty history and exits 0.
#[test]
fn resume_with_missing_history_file_is_fine() {
    let fx = fixture("resume-nohist");
    let id = "123e4567-e89b-12d3-a456-426655440043";
    let now = recent_unix();
    let record = serde_json::json!({
        "id": id,
        "created_unix": now,
        "last_used_unix": now,
        "runs": 1,
        "pr": null,
        "name": null,
        "cwd": fx.cwd.to_str().unwrap(),
    });
    std::fs::write(
        fx.sessions.join(format!("{id}.json")),
        serde_json::to_string_pretty(&record).unwrap(),
    )
    .unwrap();

    let (port, _reqs) = start_scripted_mock(vec![text_response("NOHIST_OK")]);
    let out = base_command(&fx, &format!("http://127.0.0.1:{port}"))
        .args(["--resume", id, "--print", "hello"])
        .output()
        .expect("spawn resume without history");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        out.status.success(),
        "exit: {:?}; stderr: {stderr}",
        out.status.code()
    );
    assert!(
        stderr.contains(&format!("Session: {id} (loaded)")),
        "stderr: {stderr}"
    );
}

/// OMMD_DEBUG=1 prints the injection summary to stderr.
#[test]
fn omd_debug_prints_injection_summary() {
    let fx = fixture("debug");
    let (port1, _r1) = start_scripted_mock(vec![text_response("DEBUG_SEED")]);
    let out1 = base_command(&fx, &format!("http://127.0.0.1:{port1}"))
        .args(["--print", "debug seed"])
        .output()
        .expect("spawn seed");
    assert!(out1.status.success());

    let (port2, _r2) = start_scripted_mock(vec![text_response("DEBUG_NEXT")]);
    let mut cmd = base_command(&fx, &format!("http://127.0.0.1:{port2}"));
    cmd.env("OMMD_DEBUG", "1");
    let out2 = cmd
        .args(["--continue", "--print", "debug next"])
        .output()
        .expect("spawn debug run");
    let stderr2 = String::from_utf8_lossy(&out2.stderr);
    assert!(
        out2.status.success(),
        "exit: {:?}; stderr: {stderr2}",
        out2.status.code()
    );
    assert!(
        stderr2.contains("history: injected"),
        "expected injection summary in stderr: {stderr2}"
    );
}
