//! D-022: named sessions (`--name`) get their own UUID record instead of the
//! shared placeholder `00000000-0000-0000-0000-000000000001`; `--continue`
//! selects a named session; legacy placeholder records stay resumable;
//! `--resume <non-uuid>` with no matching name exits 2 (REQ-010 AC-010-02).
//!
//! All traffic goes to a mock Anthropic Messages API on 127.0.0.1 with an
//! isolated HOME, OMMD_SESSIONS_DIR and cwd per test.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::{Arc, Mutex};
use tempfile::TempDir;

const BIN: &str = env!("CARGO_BIN_EXE_ommd");
const PLACEHOLDER: &str = "00000000-0000-0000-0000-000000000001";

struct Fixture {
    _base: TempDir,
    home: PathBuf,
    sessions: PathBuf,
    cwd: PathBuf,
}

fn fixture(tag: &str) -> Fixture {
    let base = tempfile::Builder::new()
        .prefix(&format!("ommd-d022-{tag}-"))
        .tempdir()
        .expect("create isolated dir");
    let home = base.path().join("home");
    let sessions = base.path().join("sessions");
    let cwd = base.path().join("cwd");
    let fx = Fixture { _base: base, home, sessions, cwd };
    for d in [&fx.home, &fx.sessions, &fx.cwd] {
        std::fs::create_dir_all(d).unwrap();
    }
    fx
}

/// Mock server: answers every request with a fixed text reply, captures bodies.
fn start_mock() -> (u16, Arc<Mutex<Vec<String>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock server");
    let port = listener.local_addr().unwrap().port();
    let requests = Arc::new(Mutex::new(Vec::new()));
    let reqs = Arc::clone(&requests);
    std::thread::spawn(move || {
        for stream in listener.incoming().take(16) {
            let Ok(mut stream) = stream else { break };
            let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(10)));
            let mut buf = Vec::new();
            let mut tmp = [0u8; 8192];
            while let Ok(n) = stream.read(&mut tmp) {
                if n == 0 {
                    break;
                }
                buf.extend_from_slice(&tmp[..n]);
                let text = String::from_utf8_lossy(&buf).to_string();
                if let Some(pos) = text.find("\r\n\r\n") {
                    let cl = text[..pos]
                        .lines()
                        .find_map(|l| l.to_ascii_lowercase().strip_prefix("content-length:").map(|v| v.trim().parse::<usize>().unwrap_or(0)))
                        .unwrap_or(0);
                    if buf.len() >= pos + 4 + cl {
                        if buf.starts_with(b"GET ") {
                            break;
                        }
                        reqs.lock().unwrap().push(String::from_utf8_lossy(&buf[pos + 4..]).to_string());
                        break;
                    }
                }
            }
            if buf.starts_with(b"GET ") {
                // D-060：ommd 先打 GET /v1/models 取模型上限；回 404（＝清單沒有上限），不佔腳本回覆
                let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\ncontent-type: application/json\r\ncontent-length: 2\r\nconnection: close\r\n\r\n{}");
                let _ = stream.flush();
                continue;
            }
            let body = serde_json::json!({
                "id": "msg_mock", "type": "message", "role": "assistant", "model": "mock",
                "content": [{"type": "text", "text": "OK"}],
                "stop_reason": "end_turn", "usage": {"input_tokens": 1, "output_tokens": 1}
            })
            .to_string();
            let resp = format!(
                "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
                body.len(),
                body
            );
            let _ = stream.write_all(resp.as_bytes());
        }
    });
    (port, requests)
}

fn run(fx: &Fixture, args: &[&str]) -> (Output, Arc<Mutex<Vec<String>>>) {
    let (port, reqs) = start_mock();
    let out = Command::new(BIN)
        .env("HOME", &fx.home)
        .env("OMMD_SESSIONS_DIR", &fx.sessions)
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_MODEL", "moda")
        .env_remove("OMMD_API_KEY")
        .env_remove("MODA_API_KEY")
        .env_remove("OMMD_SETTINGS_FILE")
        .env_remove("OMMD_HISTORY_BUDGET")
        .env_remove("OMMD_DEBUG")
        .current_dir(&fx.cwd)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .expect("spawn ommd");
    (out, reqs)
}

fn assert_ok(out: &Output) {
    assert!(out.status.success(), "exit: {:?}; stderr: {}", out.status.code(), String::from_utf8_lossy(&out.stderr));
}

fn records(dir: &Path) -> Vec<serde_json::Value> {
    std::fs::read_dir(dir)
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().map(|e| e == "json").unwrap_or(false))
        .filter_map(|p| serde_json::from_str(&std::fs::read_to_string(p).ok()?).ok())
        .collect()
}

fn find_named(dir: &Path, name: &str) -> serde_json::Value {
    let hits: Vec<_> = records(dir).into_iter().filter(|r| r["name"] == name).collect();
    assert_eq!(hits.len(), 1, "exactly one record named {name}: {hits:?}");
    hits[0].clone()
}

#[test]
fn named_sessions_get_distinct_uuids() {
    let fx = fixture("distinct");
    assert_ok(&run(&fx, &["--name", "alpha", "--print", "alpha prompt"]).0);
    assert_ok(&run(&fx, &["--name", "beta", "--print", "beta prompt"]).0);
    let a = find_named(&fx.sessions, "alpha");
    let b = find_named(&fx.sessions, "beta");
    assert_ne!(a["id"], b["id"]);
    for r in [&a, &b] {
        assert_ne!(r["id"], PLACEHOLDER, "must not use the shared placeholder: {r}");
        assert_eq!(r["cwd"].as_str(), Some(fx.cwd.to_string_lossy().as_ref()));
    }
    assert!(!fx.sessions.join(format!("{PLACEHOLDER}.json")).exists());
    // Each named session keeps its own transcript.
    let hist_a = std::fs::read_to_string(fx.sessions.join(format!("{}.messages.jsonl", a["id"].as_str().unwrap()))).unwrap();
    assert!(hist_a.contains("alpha prompt") && !hist_a.contains("beta prompt"), "history: {hist_a}");
}

#[test]
fn continue_selects_named_session() {
    let fx = fixture("continue");
    assert_ok(&run(&fx, &["--print", "plain prompt"]).0);
    // Age the unnamed session so the named one is unambiguously the most recent.
    let plain = records(&fx.sessions).pop().unwrap();
    let mut aged = plain.clone();
    aged["last_used_unix"] = serde_json::json!(1);
    aged["created_unix"] = serde_json::json!(1);
    let plain_path = fx.sessions.join(format!("{}.json", plain["id"].as_str().unwrap()));
    std::fs::write(&plain_path, serde_json::to_string_pretty(&aged).unwrap()).unwrap();

    assert_ok(&run(&fx, &["--name", "gamma", "--print", "gamma prompt"]).0);
    let gamma = find_named(&fx.sessions, "gamma");
    let (out, reqs) = run(&fx, &["--continue", "--print", "next"]);
    assert_ok(&out);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains(&format!("Session: {} (loaded)", gamma["id"].as_str().unwrap())), "stderr: {stderr}");
    let body = reqs.lock().unwrap()[0].clone();
    assert!(body.contains("gamma prompt"), "named session history injected: {body}");
}

#[test]
fn legacy_placeholder_record_stays_resumable() {
    let fx = fixture("legacy");
    // REQ-176：時間戳須在保留期內，否則啟動 sweep 會依 cleanupPeriodDays 刪掉此 record。
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();
    let legacy = serde_json::json!({
        "id": PLACEHOLDER, "created_unix": now, "last_used_unix": now, "runs": 1,
        "pr": null, "name": "legacy", "cwd": fx.cwd.to_string_lossy()
    });
    let legacy_path = fx.sessions.join(format!("{PLACEHOLDER}.json"));
    std::fs::write(&legacy_path, serde_json::to_string_pretty(&legacy).unwrap()).unwrap();

    // A new named session must not overwrite the legacy record.
    assert_ok(&run(&fx, &["--name", "fresh", "--print", "hi"]).0);
    let after: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&legacy_path).unwrap()).unwrap();
    assert_eq!(after["name"], "legacy");

    let (out, _) = run(&fx, &["--resume", "legacy", "--print", "hi"]);
    assert_ok(&out);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains(&format!("Session: {PLACEHOLDER} (loaded)")), "stderr: {stderr}");
}

#[test]
fn resume_non_uuid_without_match_exits_2() {
    let fx = fixture("bad-resume");
    let (out, _) = run(&fx, &["--resume", "not-a-uuid", "--print", "hi"]);
    assert_eq!(out.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("invalid session id format"), "stderr: {stderr}");
    // Unknown but well-formed UUID stays "session not found", exit 1.
    let (out, _) = run(&fx, &["--resume", "00000000-0000-4000-8000-000000000099", "--print", "hi"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("session not found"));
}
