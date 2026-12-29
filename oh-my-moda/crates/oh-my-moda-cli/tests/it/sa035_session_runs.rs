//! REQ-035 第 2 段（OQ-6）：會話存留代理的讀取不得改動 `runs`。
//! 第一次以 `--agent` 啟動並存入會話；第二次以 `--session-id` 續用、不帶 `--agent`，
//! 應沿用存留代理，且該次啟動只讓 `runs` 增加 1（唯讀讀取不得再累計）。

use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tempfile::TempDir;

const BIN: &str = env!("CARGO_BIN_EXE_ommd");
const SESSION: &str = "5b6f0c1e-2a3d-4e5f-8a9b-0c1d2e3f4a5b";
const A: &str = r#"{"reviewer":{"description":"Reviews code","prompt":"You are a code reviewer SENTINEL-R","tools":["Read","Grep"],"model":"moda"}}"#;

/// 依序回覆 `script` 並記錄 POST body；GET 回 404 且不佔腳本。
fn start_stub(script: Vec<Value>) -> (u16, Arc<Mutex<Vec<Value>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = listener.local_addr().unwrap().port();
    let requests = Arc::new(Mutex::new(Vec::new()));
    let sink = Arc::clone(&requests);
    std::thread::spawn(move || {
        let mut script = script.into_iter();
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { break };
            let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
            let mut buf = Vec::new();
            let mut tmp = [0u8; 8192];
            let mut body_req = None;
            let mut is_get = false;
            while let Ok(n) = stream.read(&mut tmp) {
                if n == 0 {
                    break;
                }
                buf.extend_from_slice(&tmp[..n]);
                let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") else { continue };
                if buf.starts_with(b"GET ") {
                    is_get = true;
                    break;
                }
                let head = String::from_utf8_lossy(&buf[..pos]).to_ascii_lowercase();
                let len: usize = head
                    .lines()
                    .find_map(|l| l.strip_prefix("content-length:").and_then(|v| v.trim().parse().ok()))
                    .unwrap_or(0);
                if buf.len() >= pos + 4 + len {
                    body_req = serde_json::from_slice::<Value>(&buf[pos + 4..]).ok();
                    break;
                }
            }
            let (status, body) = match (is_get, body_req) {
                (false, Some(req)) => {
                    sink.lock().unwrap().push(req);
                    ("200 OK", script.next().unwrap_or_else(|| text("(script exhausted)")).to_string())
                }
                _ => ("404 Not Found", "{}".to_string()),
            };
            let _ = write!(
                stream,
                "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = stream.flush();
        }
    });
    (port, requests)
}

fn message(content: Value, stop: &str) -> Value {
    json!({"id":"msg_stub","type":"message","role":"assistant","model":"stub","content":content,
        "stop_reason":stop,"usage":{"input_tokens":1,"output_tokens":1}})
}

fn text(t: &str) -> Value {
    message(json!([{"type":"text","text":t}]), "end_turn")
}

/// 執行 `ommd -p go --output-format stream-json <args>`，回傳（成功與否, stderr, 模型請求）。
fn run_p(args: &[&str], sessions: &TempDir, script: Vec<Value>) -> (bool, String, Vec<Value>) {
    let home = tempfile::tempdir().unwrap();
    let settings_file = home.path().join("settings.json");
    std::fs::write(&settings_file, "{}").unwrap();
    let work = tempfile::tempdir().unwrap();
    let (port, requests) = start_stub(script);
    let out = Command::new(BIN)
        .args(["-p", "go", "--output-format", "stream-json"])
        .args(args)
        .env("HOME", home.path())
        .env("OMMD_SESSIONS_DIR", sessions.path())
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_MODEL", "moda")
        .env("OMMD_SETTINGS_FILE", &settings_file)
        .env_remove("OMMD_API_KEY")
        .current_dir(work.path())
        .stdin(Stdio::null())
        .output()
        .expect("spawn ommd -p");
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    let reqs = requests.lock().unwrap().clone();
    (out.status.success(), stderr, reqs)
}

/// 讀會話紀錄的 `runs`。
fn runs_of(sessions: &TempDir) -> u64 {
    let raw = std::fs::read_to_string(sessions.path().join(format!("{SESSION}.json")))
        .expect("session record exists");
    let rec: Value = serde_json::from_str(&raw).expect("session record is JSON");
    rec["runs"].as_u64().expect("runs field")
}

/// OQ-6＋唯讀讀取：第二次啟動沿用存留代理，且 `runs` 只增加 1。
#[test]
fn sa035_stored_agent_read_does_not_bump_runs() {
    let sessions = tempfile::tempdir().unwrap();

    let (ok1, err1, _) = run_p(
        &["--agents", A, "--agent", "reviewer", "--session-id", SESSION],
        &sessions,
        vec![text("ok")],
    );
    assert!(ok1, "第一次啟動失敗，stderr: {err1}");
    let runs1 = runs_of(&sessions);

    let (ok2, err2, reqs2) = run_p(
        &["--agents", A, "--session-id", SESSION],
        &sessions,
        vec![text("ok")],
    );
    assert!(ok2, "第二次啟動失敗，stderr: {err2}");

    let system = reqs2.first().and_then(|r| r["system"].as_str()).unwrap_or("");
    assert!(
        system.contains("SENTINEL-R"),
        "續用會話時應沿用存留代理，system 缺 SENTINEL-R: {system}, stderr: {err2}"
    );

    let runs2 = runs_of(&sessions);
    assert_eq!(runs2, runs1 + 1, "一次啟動應只使 runs 增加 1（runs1={runs1}, runs2={runs2}）");
}
