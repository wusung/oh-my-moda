//! D-239（SA-317）：各層 `disallowedTools` 合併，以送給模型的工具清單為準（`--print`）。
//!
//! 缺陷情境：使用者禁用 `webfetch`、managed 禁用 `write`，舊行為是 managed 整組取代，
//! 使用者的 `webfetch` 禁用失效。修正後兩者都必須不在工具清單內。
//! 一律使用 127.0.0.1 mock 與隔離 HOME，不碰真實端點或金鑰。互動模式未涵蓋（需要 PTY）。

use std::io::{Read, Write};
use std::net::TcpListener;
use std::process::{Command, Output, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tempfile::TempDir;

const BIN: &str = env!("CARGO_BIN_EXE_ommd");

/// 記錄每個 POST body，回覆固定文字；GET（模型上限查詢）回 404。
fn start_mock() -> (u16, Arc<Mutex<Vec<String>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = listener.local_addr().unwrap().port();
    let reqs = Arc::new(Mutex::new(Vec::new()));
    let sink = Arc::clone(&reqs);
    std::thread::spawn(move || {
        for stream in listener.incoming().take(8) {
            let Ok(mut stream) = stream else { break };
            let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
            let mut buf = Vec::new();
            let mut tmp = [0u8; 8192];
            while let Ok(n) = stream.read(&mut tmp) {
                if n == 0 {
                    break;
                }
                buf.extend_from_slice(&tmp[..n]);
                if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                    let head = String::from_utf8_lossy(&buf[..pos]).to_ascii_lowercase();
                    let cl = head
                        .lines()
                        .find_map(|l| l.strip_prefix("content-length:").and_then(|v| v.trim().parse::<usize>().ok()))
                        .unwrap_or(0);
                    if buf.len() >= pos + 4 + cl {
                        break;
                    }
                }
            }
            if buf.starts_with(b"GET ") {
                let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\ncontent-type: application/json\r\ncontent-length: 2\r\nconnection: close\r\n\r\n{}");
                continue;
            }
            if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                sink.lock().unwrap().push(String::from_utf8_lossy(&buf[pos + 4..]).to_string());
            }
            let body = serde_json::json!({"id":"msg_mock","type":"message","role":"assistant","model":"mock",
                "content":[{"type":"text","text":"FINAL"}],"stop_reason":"end_turn",
                "usage":{"input_tokens":1,"output_tokens":1}})
            .to_string();
            let resp = format!(
                "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
                body.len(),
                body
            );
            let _ = stream.write_all(resp.as_bytes());
        }
    });
    (port, reqs)
}

/// 一次執行的結果：子行程輸出、第一個模型請求的工具名稱（小寫）。
struct Run {
    out: Output,
    tools: Vec<String>,
    _work: TempDir,
}

/// `user` 寫入隔離 HOME 的使用者設定；`managed` 以 `OMMD_MANAGED_SETTINGS_FILE` 提供；
/// `extra` 為額外 CLI 參數（例如 `--disallowed-tools`）。
fn run(user: serde_json::Value, managed: Option<serde_json::Value>, extra: &[&str]) -> Run {
    let home = tempfile::tempdir().unwrap();
    let work = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(home.path().join(".ommd")).unwrap();
    std::fs::write(home.path().join(".ommd").join("settings.json"), user.to_string()).unwrap();
    let managed_path = home.path().join("managed.json");
    std::fs::write(&managed_path, managed.unwrap_or_else(|| serde_json::json!({})).to_string()).unwrap();
    let (port, reqs) = start_mock();
    let out = Command::new(BIN)
        .args(["--print", "go"])
        .args(extra)
        .env("HOME", home.path())
        .env("OMMD_MEMORY_DIR", home.path().join("memory"))
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_MODEL", "moda")
        .env("OMMD_TRUST_WORKSPACE", "1")
        .env("OMMD_TMPDIR", home.path().join("tmp"))
        .env("OMMD_MANAGED_SETTINGS_FILE", &managed_path)
        .env_remove("OMMD_API_KEY")
        .env_remove("MODA_API_KEY")
        .env_remove("OMMD_SETTINGS_FILE")
        .current_dir(work.path())
        .stdin(Stdio::null())
        .output()
        .expect("spawn ommd");
    let body = reqs.lock().unwrap().first().cloned().unwrap_or_default();
    let tools = serde_json::from_str::<serde_json::Value>(&body)
        .ok()
        .and_then(|b| b["tools"].as_array().cloned())
        .unwrap_or_default()
        .iter()
        .filter_map(|t| t["name"].as_str().map(str::to_lowercase))
        .collect();
    Run { out, tools, _work: work }
}

fn has(r: &Run, name: &str) -> bool {
    r.tools.iter().any(|t| t == name)
}

/// 對照組：沒有任何禁用時，`write` 與 `webfetch` 都在工具清單內（否則後面的斷言沒有意義）。
#[test]
fn control_without_disables_lists_write_and_webfetch() {
    let r = run(serde_json::json!({}), None, &[]);
    assert!(r.out.status.success(), "stderr: {}", String::from_utf8_lossy(&r.out.stderr));
    assert!(has(&r, "write"), "tools: {:?}", r.tools);
    assert!(has(&r, "webfetch"), "tools: {:?}", r.tools);
}

/// 使用者禁用 webfetch、managed 禁用 write：兩者都必須不在工具清單。
#[test]
fn user_and_managed_disables_both_apply() {
    let r = run(
        serde_json::json!({"disallowedTools": ["webfetch"]}),
        Some(serde_json::json!({"disallowedTools": ["write"]})),
        &[],
    );
    assert!(!has(&r, "webfetch"), "tools: {:?}", r.tools);
    assert!(!has(&r, "write"), "tools: {:?}", r.tools);
}

/// managed 為 `[]`：使用者的禁用仍有效。
#[test]
fn managed_empty_array_keeps_user_disable() {
    let r = run(serde_json::json!({"disallowedTools": ["webfetch"]}), Some(serde_json::json!({"disallowedTools": []})), &[]);
    assert!(!has(&r, "webfetch"), "tools: {:?}", r.tools);
    assert!(has(&r, "write"), "tools: {:?}", r.tools);
}

/// 加上 `--disallowed-tools`：使用者、managed、CLI 三者全部合併。
#[test]
fn cli_disables_merge_with_user_and_managed() {
    let r = run(
        serde_json::json!({"disallowedTools": ["webfetch"]}),
        Some(serde_json::json!({"disallowedTools": ["write"]})),
        &["--disallowed-tools", "bash"],
    );
    assert!(!has(&r, "webfetch"), "tools: {:?}", r.tools);
    assert!(!has(&r, "write"), "tools: {:?}", r.tools);
    assert!(!has(&r, "bash"), "tools: {:?}", r.tools);
}
