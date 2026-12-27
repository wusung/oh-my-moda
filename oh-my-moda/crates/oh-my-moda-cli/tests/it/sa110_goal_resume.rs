//! SA-110 Redo（REQ-091 AC-091-01／AC-091-06）：goal 寫入 session transcript，
//! `--resume` 後 goal 仍 active、計時歸零；goal 事件（set／not_yet_met／achieved）
//! 寫入 `<id>.messages.jsonl`。
//!
//! 所有流量導向 127.0.0.1 stub；HOME 與 sessions 目錄為 tempdir。

use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Duration;
use tempfile::TempDir;

const BIN: &str = env!("CARGO_BIN_EXE_ommd");

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

/// Stub：每個 POST /v1/messages 都回 `reply`（回合與評估器共用）；GET /v1/models 回清單。
fn start_stub(reply: &'static str) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind stub");
    let port = listener.local_addr().expect("addr").port();
    std::thread::spawn(move || {
        for stream in listener.incoming().take(64) {
            let Ok(mut stream) = stream else { break };
            let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
            let mut buf = Vec::new();
            let mut tmp = [0u8; 8192];
            while let Ok(n) = stream.read(&mut tmp) {
                if n == 0 {
                    break;
                }
                buf.extend_from_slice(&tmp[..n]);
                if let Some(pos) = find(&buf, b"\r\n\r\n") {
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
            let line = String::from_utf8_lossy(&buf).lines().next().unwrap_or("").to_string();
            let body = if line.starts_with("GET") {
                r#"{"data":[{"id":"stub"}]}"#.to_string()
            } else {
                serde_json::json!({
                    "id": "msg_stub", "type": "message", "role": "assistant", "model": "stub",
                    "content": [{"type": "text", "text": reply}],
                    "stop_reason": "end_turn", "usage": {"input_tokens": 1, "output_tokens": 1}
                })
                .to_string()
            };
            let resp = format!(
                "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = stream.write_all(resp.as_bytes());
        }
    });
    port
}

/// 互動模式（piped stdin）送入 `input` 後 EOF；回傳 stdout。
fn run(home: &Path, port: u16, args: &[&str], input: &str) -> String {
    let mut child = Command::new(BIN)
        .args(["--interactive", "--prompt-suggestions", "false", "--model", "stub"])
        .args(args)
        .current_dir(home)
        .env("HOME", home)
        .env("OMMD_SESSIONS_DIR", home.join("sessions"))
        .env("OMMD_MEMORY_DIR", home.join("memory"))
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_TRUST_WORKSPACE", "1")
        .env("OMMD_MODEL", "stub")
        .env_remove("OMMD_API_KEY")
        .env_remove("MODA_API_KEY")
        .env_remove("OMMD_SETTINGS_FILE")
        .env_remove("OMMD_SESSION_ID")
        .env_remove("OMMD_DEFAULT_HAIKU_MODEL")
        .env_remove("CLAUDE_CODE_GOAL_CHECKIN_MINUTES")
        .env_remove("ANTHROPIC_BASE_URL")
        .env_remove("ANTHROPIC_AUTH_TOKEN")
        .env_remove("ANTHROPIC_API_KEY")
        .env_remove("ANTHROPIC_MODEL")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn ommd");
    child.stdin.take().unwrap().write_all(input.as_bytes()).unwrap();
    let out = child.wait_with_output().expect("wait");
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn goal_events(home: &Path, id: &str) -> Vec<String> {
    let path = home.join("sessions").join(format!("{id}.messages.jsonl"));
    std::fs::read_to_string(&path)
        .unwrap_or_default()
        .lines()
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
        .filter(|v| v["type"] == "goal")
        .map(|v| v["event"].as_str().unwrap_or_default().to_string())
        .collect()
}

#[test]
fn resume_restores_active_goal_and_transcript_has_events() {
    let home = TempDir::with_prefix("ommd-sa110-").unwrap();
    let id = "5a110000-0000-4000-8000-000000000006";
    let port = start_stub("Not yet met: still waiting");
    // 評估器一直回 Not yet met、模型不用工具 → 卡死保護停下，goal 保留 active。
    let first = run(home.path(), port, &["--session-id", id], "/goal qa-sa110 condition R\n/exit\n");
    assert!(first.contains("Goal set: qa-sa110 condition R"), "{first}");
    assert!(first.contains("consecutive rounds without tool use"), "{first}");

    let events = goal_events(home.path(), id);
    assert_eq!(events.first().map(String::as_str), Some("set"), "{events:?}");
    assert!(events.iter().any(|e| e == "not_yet_met"), "{events:?}");

    let resumed = run(home.path(), port, &["--resume", id], "/goal\n/exit\n");
    assert!(resumed.contains("Goal: qa-sa110 condition R"), "{resumed}");
    assert!(resumed.contains("Status: Active"), "{resumed}");
    // 計時歸零：resume 後立即查詢，已執行時長是個位數秒。
    let elapsed = resumed
        .lines()
        .find_map(|l| l.trim().strip_prefix("Elapsed: "))
        .and_then(|v| v.trim_end_matches('s').parse::<u64>().ok())
        .expect("Elapsed line");
    assert!(elapsed < 5, "{resumed}");
}

#[test]
fn achieved_goal_is_recorded_in_transcript_and_clear_is_not_restored() {
    let home = TempDir::with_prefix("ommd-sa110-").unwrap();
    let id = "5a110000-0000-4000-8000-000000000001";
    let port = start_stub("Met: done");
    let out = run(home.path(), port, &["--session-id", id], "/goal qa-sa110 condition M\n/exit\n");
    assert!(out.contains("Goal achieved: qa-sa110 condition M"), "{out}");
    assert_eq!(goal_events(home.path(), id), vec!["set", "achieved"]);

    // 已達成的紀錄可在 resume 後查看；`/goal clear` 之後再 resume 不還原。
    let resumed = run(home.path(), port, &["--resume", id], "/goal\n/goal clear\n/exit\n");
    assert!(resumed.contains("Status: Met"), "{resumed}");
    let again = run(home.path(), port, &["--resume", id], "/goal\n/exit\n");
    assert!(again.contains("No goal set."), "{again}");
}
