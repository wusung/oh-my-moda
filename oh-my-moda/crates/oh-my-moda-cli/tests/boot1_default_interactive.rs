//! BOOT-1 (BOOT-1-default-interactive): Claude Code parity — bare `ommd` enters
//! interactive mode; `ommd "<prompt>"` sends the prompt as the first interactive
//! message; non-TTY stdin without a prompt exits 2; `--help` shows `ommd` usage;
//! `--print` keeps BOOT-1 behaviour. All model traffic goes to a local
//! TcpListener mock; tests never touch the real endpoint.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const BIN: &str = env!("CARGO_BIN_EXE_ommd");
const DEADLINE: Duration = Duration::from_secs(15);

fn isolated_dir(tag: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "ommd-boot1di-{}-{}-{}",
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

/// Spawn a mock Anthropic Messages API endpoint on 127.0.0.1:0.
/// Responds with a fixed `content: [{type:"text", text:"2"}]` and records request bodies.
fn start_mock() -> (
    u16,
    std::sync::Arc<std::sync::Mutex<Vec<serde_json::Value>>>,
) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock server");
    let port = listener.local_addr().expect("local addr").port();
    let bodies = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let bodies_clone = bodies.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming().take(16) {
            let Ok(mut stream) = stream else { break };
            let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
            let bodies = bodies_clone.clone();
            std::thread::spawn(move || {
                let mut buf = Vec::with_capacity(4096);
                let mut tmp = [0u8; 4096];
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
                let (status, body) = if request_line.starts_with("POST")
                    && request_line.contains("/v1/messages")
                {
                    if let Ok(v) =
                        serde_json::from_slice::<serde_json::Value>(body_bytes.trim_ascii())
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
            });
        }
    });
    (port, bodies)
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

/// AC2: bare `ommd` with non-TTY stdin exits 2 with a clear stderr message
/// (must not block forever waiting for a terminal).
#[test]
fn bare_ommd_non_tty_exits_2() {
    let output = base_command("non-tty", "http://127.0.0.1:1")
        .output()
        .expect("spawn ommd");
    assert_eq!(
        output.status.code(),
        Some(2),
        "expected exit 2, got {:?}",
        output.status
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("not a terminal"),
        "stderr must explain the TTY requirement, got: {stderr:?}"
    );
    assert!(
        !stderr.to_lowercase().contains("panic"),
        "must not panic, got: {stderr:?}"
    );
}

/// AC1/AC5 (mocked): `ommd "<prompt>"` enters interactive mode, delivers the
/// prompt as the first user message, prints the model answer, stays in the
/// interactive loop, and exits cleanly on /exit.
#[test]
fn positional_prompt_enters_interactive_and_answers() {
    let (port, bodies) = start_mock();
    let mut child = base_command("positional", &format!("http://127.0.0.1:{port}"))
        .arg("請只回答數字：1+1=?")
        .spawn()
        .expect("spawn ommd");
    {
        let mut stdin = child.stdin.take().expect("stdin");
        stdin.write_all(b"/exit\n").expect("write /exit");
    }
    let status = wait_with_deadline(&mut child);
    let mut stdout = String::new();
    child
        .stdout
        .take()
        .expect("stdout")
        .read_to_string(&mut stdout)
        .expect("read stdout");
    let mut stderr = String::new();
    child
        .stderr
        .take()
        .expect("stderr")
        .read_to_string(&mut stderr)
        .expect("read stderr");
    assert_eq!(status.code(), Some(0), "expected exit 0, stderr: {stderr}");
    assert!(
        stdout.contains('2'),
        "stdout must contain the model answer '2', got: {stdout:?}"
    );
    assert!(
        stdout.contains("請只回答數字"),
        "stdout must echo the initial prompt, got: {stdout:?}"
    );
    assert!(
        stdout.contains("Goodbye!"),
        "/exit must terminate the session, got: {stdout:?}"
    );
    let bodies = bodies.lock().expect("lock");
    assert_eq!(bodies.len(), 1, "exactly one /v1/messages POST expected");
    let content = bodies[0]["messages"][0]["content"]
        .as_array()
        .map(|blocks| {
            blocks
                .iter()
                .filter_map(|b| b["text"].as_str())
                .collect::<String>()
        })
        .unwrap_or_default();
    assert!(
        content.contains("1+1"),
        "first message must carry the positional prompt, got: {content:?}"
    );
}

/// AC3/AC5: `--print` keeps the BOOT-1 behaviour (answer, exit 0).
#[test]
fn print_flag_still_works() {
    let (port, bodies) = start_mock();
    let output = base_command("print", &format!("http://127.0.0.1:{port}"))
        .args(["--print", "請只回答數字：1+1=?"])
        .output()
        .expect("spawn ommd");
    assert!(
        output.status.success(),
        "expected exit 0, got {:?}",
        output.status
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains('2'),
        "stdout must contain '2', got: {stdout:?}"
    );
    assert_eq!(bodies.lock().expect("lock").len(), 1);
}

/// AC4: `--help` shows `ommd` as the program name in the Usage line.
#[test]
fn help_shows_ommd_usage() {
    let output = base_command("help", "http://127.0.0.1:1")
        .arg("--help")
        .output()
        .expect("spawn ommd");
    assert!(output.status.success(), "expected exit 0");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("Usage: ommd"),
        "usage line must name ommd, got: {stdout:?}"
    );
}
