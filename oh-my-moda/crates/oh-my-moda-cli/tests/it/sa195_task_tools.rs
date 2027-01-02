//! SA-195 CLI 整合測試（前綴 sa195_）：預設會話註冊 TaskCreate／TaskGet／TaskUpdate／TaskList，
//! `OMD_ENABLE_TASKS=0` 時只保留 `todowrite`；不碰真網路，隔離 HOME 與 cwd。
//! 改環境變數與行程目錄的第一行 `crate::isolated::isolated!();`。

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tempfile::Builder;

use serde_json::{json, Value};

const SESSION: &str = "123e4567-e89b-12d3-a456-426655440000";

/// 本機 Messages API stub：依序回覆 `replies`；GET /v1/models 回 404。
fn start_stub(replies: Arc<Mutex<Vec<Value>>>) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let shared = replies.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { break };
            let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
            let mut buf = Vec::new();
            let mut tmp = [0u8; 8192];
            let mut header_end = None;
            let mut content_len = 0usize;
            loop {
                match stream.read(&mut tmp) {
                    Ok(0) => break,
                    Ok(n) => {
                        buf.extend_from_slice(&tmp[..n]);
                        if header_end.is_none() {
                            if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                                header_end = Some(pos);
                                content_len = String::from_utf8_lossy(&buf[..pos])
                                    .lines()
                                    .find_map(|l| {
                                        let l = l.to_ascii_lowercase();
                                        l.strip_prefix("content-length:")
                                            .and_then(|v| v.trim().parse::<usize>().ok())
                                    })
                                    .unwrap_or(0);
                                if buf.len() >= pos + 4 + content_len {
                                    break;
                                }
                            }
                        } else {
                            break;
                        }
                    }
                    Err(_) => break,
                }
            }
            let is_get = buf.starts_with(b"GET ");
            let (status, body): (&str, String) = if is_get {
                ("404 Not Found", "{}".to_string())
            } else {
                let next = shared.lock().unwrap().remove(0);
                ("200 OK", next.to_string())
            };
            let body = body.as_bytes();
            let _ = stream.write_all(
                format!(
                    "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
                    body.len(),
                    String::from_utf8_lossy(body)
                )
                .as_bytes(),
            );
            let _ = stream.flush();
        }
    });
    port
}

/// 隔離的 HOME／sessions／cwd 與本機 stub，回傳 (base, port)。
fn env_base() -> (tempfile::TempDir, u16) {
    let base = Builder::new().prefix("ommd-sa195-cli-").tempdir().unwrap();
    for d in ["home", "sessions", "cwd"] {
        std::fs::create_dir_all(base.path().join(d)).unwrap();
    }
    let replies = Arc::new(Mutex::new(vec![
        json!({
            "id": "msg_stub",
            "type": "message",
            "role": "assistant",
            "model": "stub",
            "content": [{"type": "tool_use", "id": "t1", "name": "taskcreate", "input": {"subject": "sa195-cli"}}],
            "stop_reason": "tool_use",
            "usage": {"input_tokens": 1, "output_tokens": 1}
        }),
        json!({
            "id": "msg_stub",
            "type": "message",
            "role": "assistant",
            "model": "stub",
            "content": [{"type": "text", "text": "done"}],
            "stop_reason": "end_turn",
            "usage": {"input_tokens": 1, "output_tokens": 1}
        }),
    ]));
    let port = start_stub(Arc::clone(&replies));
    (base, port)
}

fn run_ommd(base: &Path, port: u16, extra: &[(&str, &str)]) -> std::process::Output {
    let cwd = base.join("cwd");
    Command::new(env!("CARGO_BIN_EXE_ommd"))
        .args([
            "-p",
            "請建立一個 task，標題為 sa195-cli",
            "--session-id",
            SESSION,
            "--permission-mode",
            "bypassPermissions",
        ])
        .env("HOME", base.join("home"))
        .env("OMMD_SESSIONS_DIR", base.join("sessions"))
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_TRUST_WORKSPACE", "1")
        .env("OMMD_MODEL", "moda")
        .env_remove("OMMD_API_KEY")
        .env_remove("MODA_API_KEY")
        .env_remove("OMMD_SETTINGS_FILE")
        .env_remove("OMD_SETTINGS_FILE")
        .envs(extra.iter().cloned())
        .current_dir(&cwd)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .expect("spawn ommd")
}

fn tasks_dir(base: &tempfile::TempDir) -> std::path::PathBuf {
    base.path().join("home").join(".ommd").join("tasks")
}

/// 預設模式：model 呼叫 taskcreate 應被執行並持久化寫入 ~/.ommd/tasks/default/1.json。
#[test]
fn sa195_cli_default_task_create_persists() {
    crate::isolated::isolated!();
    let (base, port) = env_base();
    let out = run_ommd(base.path(), port, &[]);
    assert!(
        out.status.success(),
        "預設模式應成功執行 taskcreate：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("done"), "stdout: {stdout}");
    let task_file = tasks_dir(&base).join("default").join("1.json");
    assert!(task_file.is_file(), "task 應持久化寫入：{task_file:?}");
    let content = std::fs::read_to_string(&task_file).unwrap_or_default();
    assert!(content.contains("sa195-cli"), "task 內容：{content}");
    assert!(content.contains("\"id\": \"1\""), "task id：{content}");
}

/// `OMD_ENABLE_TASKS=0`：四項 Task 工具未註冊，model 呼叫 taskcreate 不得寫入任務目錄。
#[test]
fn sa195_cli_enable_tasks_0_does_not_write_tasks() {
    crate::isolated::isolated!();
    let (base, port) = env_base();
    let out = run_ommd(base.path(), port, &[("OMD_ENABLE_TASKS", "0")]);
    let _ = String::from_utf8_lossy(&out.stdout);
    let _ = String::from_utf8_lossy(&out.stderr);
    assert!(!tasks_dir(&base).is_dir(), "OMD_ENABLE_TASKS=0 時不得建立任務目錄：{:?}", tasks_dir(&base));
}
