//! SA-332（REQ-303 B 節）：以執行檔驗證環境變數 `API_TIMEOUT_MS`。
//!
//! 假端點收到 POST 後延遲送出標頭；HOME 為 tempdir，只用假 token。
#![cfg(unix)]

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const PONG: &str = r#"{"content":[{"type":"text","text":"pong"}],"stop_reason":"end_turn","usage":{"input_tokens":1,"output_tokens":1}}"#;

fn read_request(stream: &mut TcpStream) -> Option<bool> {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let (mut buf, mut tmp) = (Vec::new(), [0u8; 8192]);
    loop {
        let n = stream.read(&mut tmp).ok().filter(|&n| n > 0)?;
        buf.extend_from_slice(&tmp[..n]);
        let Some(end) = buf.windows(4).position(|w| w == b"\r\n\r\n") else { continue };
        let head = String::from_utf8_lossy(&buf[..end]).to_ascii_lowercase();
        let len = head.lines().find_map(|l| l.strip_prefix("content-length:")).map_or(0, |v| v.trim().parse().unwrap());
        if buf.len() >= end + 4 + len {
            return Some(head.starts_with("post"));
        }
    }
}

fn serve(delay: Duration) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            std::thread::spawn(move || {
                let Some(is_post) = read_request(&mut stream) else { return };
                let (status, body) = if is_post { (200, PONG) } else { (404, "{}") };
                if is_post {
                    std::thread::sleep(delay);
                }
                let len = body.len();
                let _ = write!(stream, "HTTP/1.1 {status} X\r\ncontent-type: application/json\r\ncontent-length: {len}\r\nconnection: close\r\n\r\n{body}");
            });
        }
    });
    port
}

struct Run {
    ok: bool,
    /// stdout 與 stderr。
    text: String,
    elapsed: Duration,
}

/// 端點延遲 `delay` 毫秒送標頭；閒置時限 `read` 秒，只重試一次。
fn run(delay: u64, read: &str, api_timeout: Option<&str>) -> Run {
    let home = tempfile::tempdir().unwrap();
    let port = serve(Duration::from_millis(delay));
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_ommd"));
    cmd.current_dir(home.path())
        .env("HOME", home.path())
        .env("OMMD_SESSIONS_DIR", home.path().join("sessions"))
        .env("OMMD_MEMORY_DIR", home.path().join("memory"))
        .env("OMMD_INTERRUPT_DIR", home.path().join("interrupts"))
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_MODEL", "main-model")
        .env("OMMD_TRUST_WORKSPACE", "1")
        .env("OMMD_MODEL_READ_TIMEOUT_SECS", read)
        .env("CLAUDE_CODE_MAX_RETRIES", "1")
        .env("LC_ALL", "C.UTF-8")
        .env_remove("API_TIMEOUT_MS")
        .env_remove("OMMD_API_KEY")
        .env_remove("MODA_API_KEY")
        .env_remove("OMMD_SETTINGS_FILE")
        .stdin(Stdio::null())
        .args(["-p", "hi"]);
    if let Some(value) = api_timeout {
        cmd.env("API_TIMEOUT_MS", value);
    }
    let started = Instant::now();
    let out = cmd.output().unwrap();
    let text = format!("{}\n{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    Run { ok: out.status.success(), text, elapsed: started.elapsed() }
}

/// AC-303-09：等待標頭超過時限就失敗，訊息指出變數與時間。
#[test]
fn waiting_for_headers_stops_at_the_limit() {
    let run = run(30_000, "60", Some("1000"));
    assert!(!run.ok && run.elapsed < Duration::from_secs(20), "{:?} {}", run.elapsed, run.text);
    assert!(run.text.contains("within 1000ms") && run.text.contains("set API_TIMEOUT_MS above 1000"), "{}", run.text);
}

/// AC-303-12：`0` 不限制等待標頭；未設或無效時仍以閒置時限為準，無效值警告一次。
#[test]
fn zero_waits_and_invalid_values_are_ignored_with_one_warning() {
    let zero = run(3000, "1", Some("0"));
    assert!(zero.ok && zero.text.contains("pong"), "{}", zero.text);
    for (value, warnings) in [(None, 0), (Some("abc"), 1), (Some("-1"), 1)] {
        let late = run(3000, "1", value);
        assert!(!late.ok && late.text.contains("OMMD_MODEL_READ_TIMEOUT_SECS"), "{value:?}：{}", late.text);
        assert_eq!(late.text.matches("ignoring API_TIMEOUT_MS").count(), warnings, "{value:?}：{}", late.text);
        let fast = run(0, "10", value);
        assert!(fast.ok && fast.text.contains("pong"), "{value:?}：{}", fast.text);
    }
}
