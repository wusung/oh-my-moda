//! Integration tests for `ommd session` (REQ-219: AC-219-01..08).
//! Spawns the real `ommd` binary; the in-memory session manager is empty per
//! invocation, so list shows nothing and missing-session errors are asserted.

use assert_cmd::Command;
use predicates::prelude::*;

const NIL_UUID: &str = "00000000-0000-0000-0000-000000000000";

/// REQ-219: `ommd session --help` exposes list, attach, logs, stop, kill, rm,
/// respawn, respawn-one, create (source of requirement: ommd --help session).
#[test]
fn session_help_lists_all_subcommands() {
    Command::cargo_bin("ommd")
        .unwrap()
        .args(["session", "--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("list"))
        .stdout(predicate::str::contains("attach"))
        .stdout(predicate::str::contains("logs"))
        .stdout(predicate::str::contains("stop"))
        .stdout(predicate::str::contains("kill"))
        .stdout(predicate::str::contains("rm"))
        .stdout(predicate::str::contains("respawn"))
        .stdout(predicate::str::contains("respawn-one"))
        .stdout(predicate::str::contains("create"));
}

/// AC-219-01: `session list` with no parameters lists all background sessions
/// (none in a fresh invocation) and exits 0.
#[test]
fn session_list_returns_empty_list_and_exits_zero() {
    Command::cargo_bin("ommd")
        .unwrap()
        .args(["session", "list"])
        .assert()
        .success()
        .stdout(predicate::str::contains("No background sessions."));
}

/// NFR-219-02: attaching to a missing session reports a meaningful error
/// and exits non-zero (REQ-062 FR-062-07 / AC-062-06).
#[test]
fn session_attach_missing_session_reports_error() {
    Command::cargo_bin("ommd")
        .unwrap()
        .args(["session", "attach", NIL_UUID])
        .assert()
        .failure()
        .stderr(predicate::str::contains(format!("Session not found: {NIL_UUID}")));
}

/// NFR-219-02: logs of a missing session reports a meaningful error
/// and exits non-zero (REQ-062 FR-062-07 / AC-062-06).
#[test]
fn session_logs_missing_session_reports_error() {
    Command::cargo_bin("ommd")
        .unwrap()
        .args(["session", "logs", NIL_UUID])
        .assert()
        .failure()
        .stderr(predicate::str::contains(format!("Session not found: {NIL_UUID}")));
}

/// AC-219-06: `session respawn` without id respawns the most recent session;
/// none exists → meaningful error.
#[test]
fn session_respawn_without_id_reports_when_empty() {
    Command::cargo_bin("ommd")
        .unwrap()
        .args(["session", "respawn"])
        .assert()
        .success()
        .stderr(predicate::str::contains("No background sessions to respawn"));
}

/// AC-219-07: `session respawn-one` respawns a single session; none stopped →
/// meaningful error.
#[test]
fn session_respawn_one_without_stopped_reports_error() {
    Command::cargo_bin("ommd")
        .unwrap()
        .args(["session", "respawn-one"])
        .assert()
        .success()
        .stderr(predicate::str::contains(
            "No stopped or terminated background session to respawn",
        ));
}

/// NFR-219-02: stop/rm/respawn on a missing session reports a meaningful error
/// and exits non-zero (REQ-062 FR-062-07 / AC-062-06).
#[test]
fn session_stop_kill_rm_respawn_missing_report_errors() {
    for args in [
        ["stop", NIL_UUID],
        ["kill", NIL_UUID],
        ["rm", NIL_UUID],
        ["respawn", NIL_UUID],
    ] {
        Command::cargo_bin("ommd")
            .unwrap()
            .args(["session"])
            .args(args)
            .assert()
            .failure()
            .stderr(predicate::str::contains(format!("Session not found: {NIL_UUID}")));
    }
}

/// D-008: `--print` 建立的存檔 session 可在 `session list` 中取得 id，
/// 並能以 `ommd --resume <id>` 非互動續接。
///
/// 自包含（與 tests/resume.rs 同樣做法）：每次呼叫皆用隔離的 HOME、
/// OMMD_SESSIONS_DIR 與 cwd，流量走腳本化的本機 mock Anthropic 端點，
/// 不碰真端點、真憑證或真實 HOME。
#[test]
fn d008_print_session_listed_and_resumable_by_id() {
    use std::io::{Read, Write};
    let id = "123e4567-e89b-12d3-a456-426655440030";
    let base = tempfile::Builder::new()
        .prefix("ommd-d008-")
        .tempdir()
        .expect("create isolated dir");
    let home = base.path().join("home");
    let sessions = base.path().join("sessions");
    let cwd = base.path().join("cwd");
    std::fs::create_dir_all(&home).unwrap();
    std::fs::create_dir_all(&sessions).unwrap();
    std::fs::create_dir_all(&cwd).unwrap();

    // Scripted mock: answers in order, captures request bodies.
    // D-048：回應腳本與請求紀錄分開（原本共用同一個 Vec，mock 會把請求本體當回應送回，
    // 模型回應為空；空回應現在以錯誤結束回合）。
    let responses = std::sync::Arc::new(std::sync::Mutex::new(Vec::<String>::new()));
    let reqs = std::sync::Arc::new(std::sync::Mutex::new(Vec::<String>::new()));
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind mock server");
    let port = listener.local_addr().expect("local addr").port();
    let reqs2 = std::sync::Arc::clone(&reqs);
    std::thread::spawn(move || {
        let mut idx = 0usize;
        for stream in listener.incoming().take(10) {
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
                            if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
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
                            if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                                if buf.len() >= pos + 4 + cl {
                                    break;
                                }
                            }
                        }
                    }
                    Err(_) => break,
                }
            }
            if buf.starts_with(b"GET ") {
                // D-060：ommd 先打 GET /v1/models 取模型上限；回 404（＝清單沒有上限），不佔腳本回覆
                let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\ncontent-type: application/json\r\ncontent-length: 2\r\nconnection: close\r\n\r\n{}");
                let _ = stream.flush();
                continue;
            }
            if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                let body = String::from_utf8_lossy(&buf[pos + 4..]).to_string();
                reqs2.lock().unwrap().push(body);
            }
            let text = responses.lock().unwrap().get(idx).cloned().unwrap_or_else(|| {
                r#"{"id":"msg_mock","type":"message","role":"assistant","model":"mock","content":[{"type":"text","text":"(mock script exhausted)"}],"stop_reason":"end_turn","usage":{"input_tokens":1,"output_tokens":1}}"#.to_string()
            });
            idx += 1;
            let resp = format!(
                "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
                text.len(),
                text
            );
            let _ = stream.write_all(resp.as_bytes());
            let _ = stream.flush();
        }
    });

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

    fn base_command(home: &std::path::Path, sessions: &std::path::Path, cwd: &std::path::Path, base_url: &str) -> std::process::Command {
        let mut cmd = std::process::Command::new(env!("CARGO_BIN_EXE_ommd"));
        cmd.env("HOME", home)
            .env("OMMD_SESSIONS_DIR", sessions)
            .env("OMMD_BASE_URL", base_url)
            .env("OMMD_AUTH_TOKEN", "test-fake-token")
            .env("OMMD_MODEL", "moda")
            .env_remove("OMMD_API_KEY")
            .env_remove("MODA_API_KEY")
            .env_remove("OMMD_SETTINGS_FILE")
            .env_remove("OMMD_HISTORY_BUDGET")
            .env_remove("OMMD_DEBUG")
            .current_dir(cwd)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped());
        cmd
    }

    // 1. --print 建立存檔 session 記錄（非互動）。
    let out1 = base_command(&home, &sessions, &cwd, &format!("http://127.0.0.1:{port}"))
        .args(["--session-id", id, "--print", "seed for D-008"])
        .output()
        .expect("spawn seed");
    assert!(
        out1.status.success(),
        "seed failed: {}",
        String::from_utf8_lossy(&out1.stderr)
    );

    // 2. `session list` 列出存檔 session 並可取得其 id。
    let out2 = base_command(&home, &sessions, &cwd, &format!("http://127.0.0.1:{port}"))
        .args(["session", "list"])
        .output()
        .expect("spawn session list");
    assert!(out2.status.success());
    let stdout2 = String::from_utf8_lossy(&out2.stdout);
    assert!(
        stdout2.contains("Stored sessions:") && stdout2.contains(id),
        "session list must show stored session id, got: {stdout2}"
    );

    // 3. `--resume <id>` 非互動續接成功，並注入先前歷史。
    let out3 = base_command(&home, &sessions, &cwd, &format!("http://127.0.0.1:{port}"))
        .args(["--resume", id, "--print", "after resume"])
        .output()
        .expect("spawn resume");
    assert!(out3.status.success());
    let stderr3 = String::from_utf8_lossy(&out3.stderr);
    assert!(
        stderr3.contains(&format!("Session: {id} (loaded)")),
        "expected resume loaded note, stderr: {stderr3}"
    );
    let bodies: Vec<serde_json::Value> = reqs
        .lock()
        .unwrap()
        .iter()
        .map(|b| serde_json::from_str(b).expect("request body must be JSON"))
        .collect();
    let joined: String = bodies
        .iter()
        .flat_map(|b| {
            b["messages"]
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
        })
        .collect::<Vec<_>>()
        .join("\n---\n");
    assert!(
        joined.contains("seed for D-008"),
        "resumed session must inject prior history: {joined}"
    );
}
