//! BOOT-1b: `--model` / `--list-models` / interactive `/model` — the endpoint's
//! `/v1/models` is the single source of truth for the model list. All network
//! traffic goes to a local TcpListener mock; tests never touch the real network.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const BIN: &str = env!("CARGO_BIN_EXE_ommd");
const DEADLINE: Duration = Duration::from_secs(60);
const MODELS_BODY: &str = r#"{"data":[{"id":"moda"},{"id":"alpha-model"},{"id":"beta-model"}]}"#;

fn isolated_dir(tag: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "ommd-boot1b-{}-{}-{}",
        tag,
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ));
    std::fs::create_dir_all(&dir).expect("create isolated dir");
    dir
}

struct MockHandle {
    port: u16,
    /// Bodies of all POSTed /v1/messages requests, in order.
    message_bodies: Arc<Mutex<Vec<serde_json::Value>>>,
}

/// Spawn a mock endpoint serving GET /v1/models and POST /v1/messages.
/// When `models_ok` is false, /v1/models returns HTTP 500.
fn start_mock(models_ok: bool) -> MockHandle {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock server");
    let port = listener.local_addr().expect("local addr").port();
    let message_bodies = Arc::new(Mutex::new(Vec::new()));
    let bodies = Arc::clone(&message_bodies);
    std::thread::spawn(move || {
        for stream in listener.incoming().take(16) {
            let Ok(mut stream) = stream else { break };
            let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
            let mut buf = Vec::with_capacity(4096);
            let mut tmp = [0u8; 8192];
            loop {
                match std::io::Read::read(&mut stream, &mut tmp) {
                    Ok(0) => break,
                    Ok(n) => {
                        buf.extend_from_slice(&tmp[..n]);
                        if let Some(pos) = find_subslice(&buf, b"\r\n\r\n") {
                            let headers = String::from_utf8_lossy(&buf[..pos]).to_lowercase();
                            let content_length: usize = headers
                                .lines()
                                .find_map(|l| l.strip_prefix("content-length:"))
                                .and_then(|v| v.trim().parse().ok())
                                .unwrap_or(0);
                            if buf.len() >= pos + 4 + content_length {
                                break;
                            }
                        }
                    }
                    Err(_) => break,
                }
            }
            let header_end = find_subslice(&buf, b"\r\n\r\n").unwrap_or(buf.len());
            let head = String::from_utf8_lossy(&buf[..header_end]).to_string();
            let request_line = head.lines().next().unwrap_or("").to_string();
            let body_bytes = &buf[header_end.min(buf.len())..];
            let (status, body) = if request_line.starts_with("GET")
                && request_line.contains("/v1/models")
            {
                if models_ok {
                    ("200 OK", MODELS_BODY.to_string())
                } else {
                    (
                        "500 Internal Server Error",
                        r#"{"error":"model list unavailable"}"#.to_string(),
                    )
                }
            } else if request_line.starts_with("POST") && request_line.contains("/v1/messages") {
                if let Ok(v) = serde_json::from_slice::<serde_json::Value>(body_bytes.trim_ascii())
                {
                    bodies.lock().expect("lock").push(v);
                }
                (
                    "200 OK",
                    r#"{"id":"msg_mock","type":"message","role":"assistant","model":"mock","content":[{"type":"text","text":"2"}],"stop_reason":"end_turn","usage":{"input_tokens":1,"output_tokens":1}}"#.to_string(),
                )
            } else {
                ("404 Not Found", r#"{"error":"not found"}"#.to_string())
            };
            let resp = format!(
                "HTTP/1.1 {}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
                status,
                body.len(),
                body
            );
            let _ = stream.write_all(resp.as_bytes());
            let _ = stream.flush();
        }
    });
    MockHandle {
        port,
        message_bodies,
    }
}

fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

fn base_command(tag: &str, base_url: &str) -> Command {
    let home = isolated_dir(&format!("{tag}-home"));
    let sessions = isolated_dir(&format!("{tag}-sessions"));
    let mut cmd = Command::new(BIN);
    cmd.env("HOME", &home)
        .env("OMMD_SESSIONS_DIR", &sessions)
        .env("OMMD_BASE_URL", base_url)
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env_remove("OMMD_API_KEY")
        .env_remove("OMMD_MODEL")
        .env_remove("OMMD_SETTINGS_FILE")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    cmd
}

fn wait_with_deadline(child: &mut std::process::Child) -> std::process::ExitStatus {
    let start = Instant::now();
    loop {
        match child.try_wait().expect("try_wait failed") {
            Some(status) => return status,
            None => {
                assert!(
                    start.elapsed() < DEADLINE,
                    "ommd did not exit within {:?}",
                    DEADLINE
                );
                std::thread::sleep(Duration::from_millis(50));
            }
        }
    }
}

/// AC1: `--list-models` prints the endpoint's model ids, one per line, exit 0.
#[test]
fn list_models_prints_endpoint_models() {
    let mock = start_mock(true);
    let output = base_command("list", &format!("http://127.0.0.1:{}", mock.port))
        .arg("--list-models")
        .output()
        .expect("spawn ommd");
    assert!(
        output.status.success(),
        "expected exit 0, got {:?}; stderr: {}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    let lines: Vec<&str> = stdout.lines().collect();
    assert_eq!(
        lines,
        vec!["moda", "alpha-model", "beta-model"],
        "stdout must list exactly the endpoint models, got: {stdout:?}"
    );
}

/// AC2/AC3: --print works with each model from the list.
#[test]
fn print_with_each_listed_model_succeeds() {
    for model in ["alpha-model", "beta-model"] {
        let mock = start_mock(true);
        let output = base_command(
            &format!("print-{model}"),
            &format!("http://127.0.0.1:{}", mock.port),
        )
        .args(["--model", model, "--print", "請只回答數字：1+1=?"])
        .output()
        .expect("spawn ommd");
        assert!(
            output.status.success(),
            "--model {model}: expected exit 0, got {:?}; stderr: {}",
            output.status,
            String::from_utf8_lossy(&output.stderr)
        );
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(
            stdout.contains('2'),
            "--model {model}: stdout must contain '2', got: {stdout:?}"
        );
        let bodies = mock.message_bodies.lock().expect("lock");
        assert_eq!(bodies.len(), 1, "exactly one /v1/messages POST expected");
        assert_eq!(
            bodies[0]["model"].as_str(),
            Some(model),
            "request must carry the requested model"
        );
    }
}

/// AC4: --print with an unknown --model exits non-zero and stderr lists the available models.
#[test]
fn print_with_unknown_model_fails_with_available_list() {
    let mock = start_mock(true);
    let output = base_command("unknown-model", &format!("http://127.0.0.1:{}", mock.port))
        .args(["--model", "no-such-model", "--print", "hi"])
        .output()
        .expect("spawn ommd");
    assert_ne!(output.status.code(), Some(0), "expected non-zero exit code");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("no-such-model"),
        "stderr must name the rejected model, got: {stderr:?}"
    );
    for m in ["moda", "alpha-model", "beta-model"] {
        assert!(
            stderr.contains(m),
            "stderr must contain available model {m:?}, got: {stderr:?}"
        );
    }
    assert!(
        !stderr.to_lowercase().contains("panic"),
        "must not panic, got: {stderr:?}"
    );
    assert!(
        mock.message_bodies.lock().expect("lock").is_empty(),
        "no /v1/messages call may be made for a rejected model"
    );
}

/// /v1/models fetch failure: --list-models exits 1 with a reason; --model exits 1 as well.
#[test]
fn list_models_unreachable_endpoint_exits_nonzero() {
    let output = base_command("list-down", "http://127.0.0.1:1")
        .arg("--list-models")
        .output()
        .expect("spawn ommd");
    assert_ne!(output.status.code(), Some(0), "expected non-zero exit code");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("ommd:"),
        "stderr must carry an ommd error prefix, got: {stderr:?}"
    );
    assert!(
        stderr.contains("127.0.0.1"),
        "stderr must name the endpoint host, got: {stderr:?}"
    );
}

#[test]
fn model_flag_unreachable_endpoint_exits_nonzero() {
    let output = base_command("model-down", "http://127.0.0.1:1")
        .args(["--model", "moda", "--print", "hi"])
        .output()
        .expect("spawn ommd");
    assert_ne!(output.status.code(), Some(0), "expected non-zero exit code");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("ommd:"),
        "stderr must carry an ommd error prefix, got: {stderr:?}"
    );
    assert!(
        stderr.contains("127.0.0.1"),
        "stderr must name the endpoint host, got: {stderr:?}"
    );
}

/// AC5: interactive /model lists models (current marked), rejects unknown names
/// with the available list, switches on success, and subsequent input uses the
/// switched model.
#[test]
fn interactive_model_list_switch_and_use() {
    let mock = start_mock(true);
    let mut cmd = base_command(
        "interactive-model",
        &format!("http://127.0.0.1:{}", mock.port),
    );
    let mut child = cmd
        .args(["--interactive", "--prompt-suggestions", "false"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn ommd");
    {
        let mut stdin = child.stdin.take().expect("stdin");
        stdin
            .write_all(
                "/model\n/model no-such-model\n/model beta-model\n請只回答數字：1+1=?\n/exit\n"
                    .as_bytes(),
            )
            .expect("write to stdin");
    }
    let status = wait_with_deadline(&mut child);
    let mut stdout = String::new();
    child
        .stdout
        .take()
        .unwrap()
        .read_to_string(&mut stdout)
        .unwrap();
    let mut stderr = String::new();
    child
        .stderr
        .take()
        .unwrap()
        .read_to_string(&mut stderr)
        .unwrap();

    assert!(
        status.success(),
        "expected exit 0, got {status:?}; stderr: {stderr}"
    );
    // /model lists models, marking the current (default: moda) with '*'.
    assert!(
        stdout.contains("* moda"),
        "stdout must mark current model, got: {stdout:?}"
    );
    assert!(
        stdout.contains("alpha-model"),
        "stdout must list alpha-model, got: {stdout:?}"
    );
    assert!(
        stdout.contains("beta-model"),
        "stdout must list beta-model, got: {stdout:?}"
    );
    // Unknown model: error with the available list, no switch.
    assert!(
        stderr.contains("no-such-model"),
        "stderr must name the rejected model, got: {stderr:?}"
    );
    assert!(
        stderr.contains("alpha-model"),
        "stderr must contain the available list, got: {stderr:?}"
    );
    assert!(
        !stdout.contains("Model switched to no-such-model"),
        "must not switch to unknown model, got: {stdout:?}"
    );
    // Successful switch is announced.
    assert!(
        stdout.contains("Model switched to beta-model"),
        "stdout must confirm the switch, got: {stdout:?}"
    );
    // The question was answered.
    assert!(
        stdout.contains('2'),
        "stdout must contain the model answer '2', got: {stdout:?}"
    );
    // The request after the switch carried the new model.
    let bodies = mock.message_bodies.lock().expect("lock");
    assert_eq!(bodies.len(), 1, "exactly one /v1/messages POST expected");
    assert_eq!(
        bodies[0]["model"].as_str(),
        Some("beta-model"),
        "request after /model switch must use the switched model"
    );
}

/// /model with the endpoint's model list failing: prints the error and keeps the
/// current model for subsequent requests.
#[test]
fn interactive_model_fetch_failure_keeps_current_model() {
    let mock = start_mock(false);
    let mut cmd = base_command(
        "interactive-model-down",
        &format!("http://127.0.0.1:{}", mock.port),
    );
    let mut child = cmd
        .args(["--interactive", "--prompt-suggestions", "false"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn ommd");
    {
        let mut stdin = child.stdin.take().expect("stdin");
        stdin
            .write_all("/model\n請只回答數字：1+1=?\n/exit\n".as_bytes())
            .expect("write to stdin");
    }
    let status = wait_with_deadline(&mut child);
    let mut stdout = String::new();
    child
        .stdout
        .take()
        .unwrap()
        .read_to_string(&mut stdout)
        .unwrap();
    let mut stderr = String::new();
    child
        .stderr
        .take()
        .unwrap()
        .read_to_string(&mut stderr)
        .unwrap();

    assert!(
        status.success(),
        "expected exit 0, got {status:?}; stderr: {stderr}"
    );
    assert!(
        stderr.contains("ommd:"),
        "stderr must carry an ommd error for the failed list fetch, got: {stderr:?}"
    );
    let bodies = mock.message_bodies.lock().expect("lock");
    assert_eq!(bodies.len(), 1, "exactly one /v1/messages POST expected");
    assert_eq!(
        bodies[0]["model"].as_str(),
        Some("moda"),
        "model must remain the default 'moda' after a failed /model"
    );
}
