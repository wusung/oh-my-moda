//! D-008 Redo：`ommd --resume <id>` 未給 prompt 且 stdin 非終端時的非互動續接。
//!
//! 驗收（docs/acceptance/D-008.md #2）以 `ommd --resume <id> </dev/null` 實測，
//! 舊行為為「no prompt given and stdin is not a terminal」rc=2。
//! 修正後：stdin 為空 → 印出已續接的 session id、rc=0；stdin 有內容 → 當作 prompt 走 `--print`。
//!
//! 自包含：隔離的 HOME、OMMD_SESSIONS_DIR 與 cwd，流量走本機 mock Anthropic 端點。

use std::io::{Read, Write};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};

const ID: &str = "123e4567-e89b-12d3-a456-426655440031";

/// 回固定 assistant 文字的 mock 端點；收到的 request body 存入回傳的 Vec。
fn spawn_mock() -> (u16, Arc<Mutex<Vec<String>>>) {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind mock server");
    let port = listener.local_addr().expect("local addr").port();
    let bodies = Arc::new(Mutex::new(Vec::new()));
    let sink = Arc::clone(&bodies);
    std::thread::spawn(move || {
        for stream in listener.incoming().take(16) {
            let Ok(mut stream) = stream else { break };
            let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(10)));
            let mut buf = Vec::new();
            let mut tmp = [0u8; 8192];
            loop {
                match stream.read(&mut tmp) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => buf.extend_from_slice(&tmp[..n]),
                }
                if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                    let headers = String::from_utf8_lossy(&buf[..pos]).to_ascii_lowercase();
                    let cl = headers
                        .lines()
                        .find_map(|l| l.strip_prefix("content-length:").and_then(|v| v.trim().parse::<usize>().ok()))
                        .unwrap_or(0);
                    if buf.len() >= pos + 4 + cl {
                        sink.lock().unwrap().push(String::from_utf8_lossy(&buf[pos + 4..]).to_string());
                        break;
                    }
                }
            }
            let text = r#"{"id":"msg_mock","type":"message","role":"assistant","model":"mock","content":[{"type":"text","text":"mock reply"}],"stop_reason":"end_turn","usage":{"input_tokens":1,"output_tokens":1}}"#;
            let resp = format!(
                "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
                text.len(),
                text
            );
            let _ = stream.write_all(resp.as_bytes());
            let _ = stream.flush();
        }
    });
    (port, bodies)
}

fn ommd(dir: &std::path::Path, port: u16) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_ommd"));
    cmd.env("HOME", dir.join("home"))
        .env("OMMD_SESSIONS_DIR", dir.join("sessions"))
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_TRUST_WORKSPACE", "1")
        .env("OMMD_MODEL", "moda") // D-064: no implicit default model
        .env_remove("OMMD_API_KEY")
        .env_remove("MODA_API_KEY")
        .env_remove("OMMD_SETTINGS_FILE")
        .env_remove("OMMD_HISTORY_BUDGET")
        .env_remove("OMMD_DEBUG")
        .current_dir(dir.join("cwd"))
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    cmd
}

fn setup() -> (tempfile::TempDir, u16, Arc<Mutex<Vec<String>>>) {
    let base = tempfile::Builder::new().prefix("ommd-d008r-").tempdir().expect("tempdir");
    for d in ["home", "sessions", "cwd"] {
        std::fs::create_dir_all(base.path().join(d)).unwrap();
    }
    let (port, bodies) = spawn_mock();
    let seed = ommd(base.path(), port)
        .args(["--session-id", ID, "--print", "seed for D-008 redo"])
        .stdin(Stdio::null())
        .output()
        .expect("spawn seed");
    assert!(seed.status.success(), "seed failed: {}", String::from_utf8_lossy(&seed.stderr));
    (base, port, bodies)
}

/// 驗收 #2：`ommd --resume <id> </dev/null` 成功（rc=0）並印出續接的 session id。
#[test]
fn d008_resume_by_id_without_prompt_and_empty_stdin_succeeds() {
    let (base, port, _bodies) = setup();
    let out = ommd(base.path(), port)
        .args(["--resume", ID])
        .stdin(Stdio::null())
        .output()
        .expect("spawn resume");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "rc={:?} stdout={stdout} stderr={stderr}", out.status.code());
    assert!(stderr.contains(&format!("Session: {ID} (loaded)")), "stderr: {stderr}");
    assert!(stdout.contains(&format!("Session {ID} resumed")), "stdout: {stdout}");
    assert!(!stderr.contains("no prompt given"), "stderr: {stderr}");
}

/// `echo "<prompt>" | ommd --resume <id>`：stdin 內容作為 prompt 續接，並注入先前歷史。
#[test]
fn d008_resume_by_id_with_piped_stdin_runs_prompt_on_session() {
    let (base, port, bodies) = setup();
    let mut child = ommd(base.path(), port)
        .args(["--resume", ID])
        .stdin(Stdio::piped())
        .spawn()
        .expect("spawn resume");
    child.stdin.take().unwrap().write_all(b"piped follow-up\n").unwrap();
    let out = child.wait_with_output().expect("wait resume");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "stderr: {}", String::from_utf8_lossy(&out.stderr));
    assert!(stdout.contains("mock reply"), "stdout: {stdout}");
    let last = bodies.lock().unwrap().last().cloned().expect("resume request");
    assert!(last.contains("seed for D-008 redo"), "history not injected: {last}");
    assert!(last.contains("piped follow-up"), "piped prompt missing: {last}");
}
