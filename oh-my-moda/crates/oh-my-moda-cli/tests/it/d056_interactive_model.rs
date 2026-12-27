//! D-056: 互動模式沒帶 `--model` 時，模型解析須與 `-p` 一致
//! （`Settings::model_name()`：settings `model` → `OMMD_MODEL` → 未設定〔D-064 起不再退回 "moda"〕），
//! 不得寫死 `moda`。Claude Code 互動與 `-p` 用同一套模型解析順序。
//!
//! 所有流量導向 127.0.0.1 stub；HOME 為 tempdir，不碰真實 ~/.ommd／~/.claude。

use std::io::{Read, Write};
use std::net::TcpListener;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tempfile::TempDir;

const BIN: &str = env!("CARGO_BIN_EXE_ommd");
const DEADLINE: Duration = Duration::from_secs(20);

fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

/// `--model` 啟動時以 /v1/models 驗證；清單含三個測試模型。
const MODELS_BODY: &str =
    r#"{"data":[{"id":"x"},{"id":"probe-env-model"},{"id":"probe-settings-model"}]}"#;

/// Stub：POST /v1/messages 記錄 body 的 `model` 並回 end_turn；
/// GET /v1/models 回 [`MODELS_BODY`]；其他請求回 404。
fn start_stub() -> (u16, Arc<Mutex<Vec<String>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind stub");
    let port = listener.local_addr().expect("local addr").port();
    let models = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&models);
    std::thread::spawn(move || {
        for stream in listener.incoming().take(32) {
            let Ok(mut stream) = stream else { break };
            let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
            let mut buf = Vec::with_capacity(4096);
            let mut tmp = [0u8; 8192];
            loop {
                match stream.read(&mut tmp) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => {
                        buf.extend_from_slice(&tmp[..n]);
                        if let Some(pos) = find_subslice(&buf, b"\r\n\r\n") {
                            let head = String::from_utf8_lossy(&buf[..pos]).to_lowercase();
                            let cl: usize = head
                                .lines()
                                .find_map(|l| l.strip_prefix("content-length:"))
                                .and_then(|v| v.trim().parse().ok())
                                .unwrap_or(0);
                            if buf.len() >= pos + 4 + cl {
                                break;
                            }
                        }
                    }
                }
            }
            let pos = find_subslice(&buf, b"\r\n\r\n").unwrap_or(buf.len());
            let request_line = String::from_utf8_lossy(&buf[..pos]).lines().next().unwrap_or("").to_string();
            let (status, body) = if request_line.starts_with("POST") && request_line.contains("/v1/messages") {
                if let Ok(v) = serde_json::from_slice::<serde_json::Value>(&buf[(pos + 4).min(buf.len())..]) {
                    if let Some(m) = v["model"].as_str() {
                        seen.lock().unwrap().push(m.to_string());
                    }
                }
                (
                    "200 OK",
                    r#"{"id":"msg_stub","type":"message","role":"assistant","model":"stub","content":[{"type":"text","text":"pong"}],"stop_reason":"end_turn","usage":{"input_tokens":1,"output_tokens":1}}"#,
                )
            } else if request_line.starts_with("GET") && request_line.contains("/v1/models") {
                ("200 OK", MODELS_BODY)
            } else {
                ("404 Not Found", r#"{"error":"not found"}"#)
            };
            let resp = format!(
                "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = stream.write_all(resp.as_bytes());
            let _ = stream.flush();
        }
    });
    (port, models)
}

struct Run {
    stdout: String,
    stderr: String,
    models: Vec<String>,
}

/// 以互動模式（piped stdin）送一則訊息後 EOF；回傳輸出與 stub 收到的 model。
fn run_interactive(extra_args: &[&str], env_model: Option<&str>, settings_json: Option<&str>) -> Run {
    let home = TempDir::with_prefix("ommd-d056-home-").expect("home");
    let sessions = TempDir::with_prefix("ommd-d056-sessions-").expect("sessions");
    if let Some(json) = settings_json {
        let dir = home.path().join(".ommd");
        std::fs::create_dir_all(&dir).expect("mkdir .ommd");
        std::fs::write(dir.join("settings.json"), json).expect("write settings");
    }
    let (port, models) = start_stub();
    let mut cmd = Command::new(BIN);
    cmd.args(["--interactive", "--prompt-suggestions", "false"])
        .args(extra_args)
        .env("HOME", home.path())
        .env("OMMD_SESSIONS_DIR", sessions.path())
        .env("OMMD_MEMORY_DIR", sessions.path())
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_TRUST_WORKSPACE", "1")
        .env_remove("OMMD_API_KEY")
        .env_remove("MODA_API_KEY")
        .env_remove("OMMD_MODEL")
        .env_remove("OMMD_SETTINGS_FILE")
        .env_remove("OMD_SETTINGS_FILE")
        .env_remove("ANTHROPIC_MODEL")
        .env_remove("ANTHROPIC_BASE_URL")
        .env_remove("ANTHROPIC_AUTH_TOKEN")
        .env_remove("ANTHROPIC_API_KEY")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if let Some(m) = env_model {
        cmd.env("OMMD_MODEL", m);
    }
    let mut child = cmd.spawn().expect("spawn ommd");
    {
        let mut stdin = child.stdin.take().expect("stdin");
        stdin.write_all(b"ping\n").expect("write stdin");
    }
    let start = Instant::now();
    while child.try_wait().expect("try_wait").is_none() {
        if start.elapsed() > DEADLINE {
            let _ = child.kill();
            let _ = child.wait();
            panic!("ommd 未在 {DEADLINE:?} 內結束");
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    let mut stdout = String::new();
    let mut stderr = String::new();
    child.stdout.take().unwrap().read_to_string(&mut stdout).unwrap();
    child.stderr.take().unwrap().read_to_string(&mut stderr).unwrap();
    let models = models.lock().unwrap().clone();
    Run { stdout, stderr, models }
}

fn assert_model(run: &Run, expected: &str) {
    assert!(
        !run.models.is_empty() && run.models.iter().all(|m| m == expected),
        "stub 應只收到 model={expected}，實際 {:?}\nstdout:\n{}\nstderr:\n{}",
        run.models, run.stdout, run.stderr
    );
    assert!(
        run.stdout.contains(&format!("Model: {expected}")),
        "歡迎畫面應顯示 `Model: {expected}`\nstdout:\n{}",
        run.stdout
    );
}

/// (a) OMMD_MODEL、不帶 --model → 送出與歡迎畫面都用 OMMD_MODEL。
#[test]
fn d056_a_env_model_used_without_flag() {
    let run = run_interactive(&[], Some("probe-env-model"), None);
    assert_model(&run, "probe-env-model");
}

/// (b) settings.json `model`、未設 OMMD_MODEL → 用 settings 的模型。
#[test]
fn d056_b_settings_model_used_without_flag() {
    let run = run_interactive(&[], None, Some(r#"{"model":"probe-settings-model"}"#));
    assert_model(&run, "probe-settings-model");
}

/// (c) 帶 --model 時仍以旗標為準（即使 OMMD_MODEL 與 settings 都有設）。
#[test]
fn d056_c_flag_overrides_env_and_settings() {
    let run = run_interactive(
        &["--model", "x"],
        Some("probe-env-model"),
        Some(r#"{"model":"probe-settings-model"}"#),
    );
    assert_model(&run, "x");
}
