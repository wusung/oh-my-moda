//! BOOT-1: `ommd --print` / `--interactive` must call the model endpoint and
//! print the model's answer, using OMMD_* configuration with an isolated
//! environment. All network traffic goes to a local TcpListener mock; tests
//! never touch the real endpoint.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};
use tempfile::TempDir;

const BIN: &str = env!("CARGO_BIN_EXE_ommd");
const DEADLINE: Duration = Duration::from_secs(15);

fn isolated_dir(tag: &str) -> TempDir {
    tempfile::Builder::new()
        .prefix(&format!("ommd-boot1-{tag}-"))
        .tempdir()
        .expect("create isolated dir")
}

/// Spawn a mock Anthropic Messages API endpoint on 127.0.0.1:0.
/// Responds to every request with a fixed `content: [{type:"text", text:"2"}]`.
/// Returns the port.
fn start_mock_anthropic() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock server");
    let port = listener.local_addr().expect("local addr").port();
    std::thread::spawn(move || {
        for stream in listener.incoming().take(8) {
            let Ok(mut stream) = stream else { break };
            let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
            // Read the full request (headers + Content-Length body) before responding.
            let mut buf = Vec::with_capacity(4096);
            let mut tmp = [0u8; 4096];
            let mut content_length: Option<usize> = None;
            loop {
                match std::io::Read::read(&mut stream, &mut tmp) {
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
            let body = r#"{"id":"msg_mock","type":"message","role":"assistant","model":"mock","content":[{"type":"text","text":"2"}],"stop_reason":"end_turn","usage":{"input_tokens":1,"output_tokens":1}}"#;
            let resp = format!(
                "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
                body.len(),
                body
            );
            let _ = stream.write_all(resp.as_bytes());
            let _ = stream.flush();
        }
    });
    port
}

fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

fn base_command(tag: &str, base_url: &str) -> (Command, TempDir) {
    let home = isolated_dir(&format!("{tag}-home"));
    let sessions = isolated_dir(&format!("{tag}-sessions"));
    let mut cmd = Command::new(BIN);
    cmd.env("HOME", home.path())
        .env("OMMD_SESSIONS_DIR", sessions.path())
        .env("OMMD_BASE_URL", base_url)
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_TRUST_WORKSPACE", "1")
        .env("OMMD_MODEL", "moda") // D-064: no implicit default model
        .env_remove("OMMD_API_KEY")
        .env_remove("OMMD_SETTINGS_FILE")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    (cmd, home)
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

/// AC-BOOT-1-1: `--print` prints the model's answer, not the question echo.
#[test]
fn print_outputs_model_answer() {
    let port = start_mock_anthropic();
    let (mut cmd, _home) = base_command("print-ok", &format!("http://127.0.0.1:{port}"));
    let output = cmd
        .args(["--print", "請只回答數字：1+1=?"])
        .output()
        .expect("spawn ommd");
    assert!(
        output.status.success(),
        "expected exit 0, got {:?}; stderr: {}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains('2'),
        "stdout must contain the model answer '2', got: {stdout:?}"
    );
    assert!(
        !stdout.contains("請只回答數字"),
        "stdout must not echo the prompt, got: {stdout:?}"
    );
}

/// AC-BOOT-1-3: unreachable endpoint -> non-zero exit, clear stderr, no panic.
#[test]
fn print_unreachable_endpoint_fails_cleanly() {
    let (mut cmd, _home) = base_command("print-down", "http://127.0.0.1:1");
    cmd.env("CLAUDE_CODE_MAX_RETRIES", "1"); // D-106：預設重試 10 次約需 160 秒
    let output = cmd.args(["--print", "hello"]).output().expect("spawn ommd");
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
    assert!(
        !stderr.to_lowercase().contains("panic"),
        "must not panic, got: {stderr:?}"
    );
}

/// AC-BOOT-1-2: interactive non-slash input gets the model answer; /exit quits.
#[test]
fn interactive_prints_model_answer_and_exits() {
    let port = start_mock_anthropic();
    let (mut cmd, _home) = base_command("interactive", &format!("http://127.0.0.1:{port}"));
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
            .write_all("請只回答數字：1+1=?\n/exit\n".as_bytes())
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
        stdout.contains('2'),
        "stdout must contain the model answer '2', got: {stdout:?}"
    );
    assert!(
        !stdout.contains("Non-slash input"),
        "must not print the old placeholder, got: {stdout:?}"
    );
}
