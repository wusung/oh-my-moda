//! Shared helpers for integration tests: a local mock of the Anthropic
//! Messages API so tests never touch the real network or real credentials.
//!
//! The mock echoes the last user message back as the assistant text, which
//! keeps legacy assertions that expect the prompt to appear on stdout green.

use std::io::{Read, Write};
use std::net::TcpListener;

static SHARED_HOME: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();

/// A temp dir used as HOME for spawned ommd processes so tests never read the
/// developer's real ~/.claude/settings.json.
pub fn isolated_home() -> &'static std::path::Path {
    SHARED_HOME.get_or_init(|| {
        let dir = std::env::temp_dir().join(format!(
            "ommd-test-home-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        std::fs::create_dir_all(&dir).expect("create isolated HOME");
        dir
    })
}

fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

/// Start a mock Anthropic Messages API on 127.0.0.1:0.
/// Responds to every POST with the echo of the last user message as text.
/// Returns the port.
pub fn start_echo_mock() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock server");
    let port = listener.local_addr().expect("local addr").port();
    std::thread::spawn(move || {
        for stream in listener.incoming().take(64) {
            let Ok(mut stream) = stream else { break };
            let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(10)));
            let mut buf = Vec::with_capacity(4096);
            let mut tmp = [0u8; 8192];
            loop {
                match stream.read(&mut tmp) {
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
            let echo = find_subslice(&buf, b"\r\n\r\n")
                .and_then(|pos| serde_json::from_slice::<serde_json::Value>(&buf[pos + 4..]).ok())
                .and_then(|v| v["messages"].as_array().and_then(|m| m.last().cloned()))
                .and_then(|m| match &m["content"] {
                    serde_json::Value::String(s) => Some(s.clone()),
                    serde_json::Value::Array(blocks) => {
                        let text: String = blocks
                            .iter()
                            .filter(|b| b["type"].as_str() == Some("text"))
                            .filter_map(|b| b["text"].as_str())
                            .collect();
                        if text.is_empty() { None } else { Some(text) }
                    }
                    _ => None,
                })
                .unwrap_or_else(|| "mock".to_string());
            let payload = serde_json::json!({
                "id": "msg_mock",
                "type": "message",
                "role": "assistant",
                "model": "mock",
                "content": [{"type": "text", "text": echo}],
                "stop_reason": "end_turn",
                "usage": {"input_tokens": 1, "output_tokens": 1}
            })
            .to_string();
            let resp = format!(
                "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
                payload.len(),
                payload
            );
            let _ = stream.write_all(resp.as_bytes());
            let _ = stream.flush();
        }
    });
    port
}

/// Point a spawned ommd at the echo mock and an isolated HOME.
/// Returns the port used, so callers may assert against it if needed.
pub fn with_mock_env(cmd: &mut assert_cmd::Command) -> u16 {
    let port = start_echo_mock();
    cmd.env("ANTHROPIC_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("ANTHROPIC_AUTH_TOKEN", "test-fake-token")
        .env_remove("ANTHROPIC_API_KEY")
        .env_remove("OMD_SETTINGS_FILE")
        .env("HOME", isolated_home());
    port
}
