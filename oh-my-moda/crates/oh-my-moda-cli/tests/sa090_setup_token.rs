//! SA-090 / REQ-079：`ommd setup-token` 以 stdin 接收 moda 簽發憑證、以端點驗證後才存，
//! `-p` 以此憑證認證、401 時顯示失效訊息。所有網路流量只到本機 TcpListener 假端點，
//! HOME 隔離到臨時目錄；測試用憑證為假值。

use std::io::{Read, Write};
use std::net::TcpListener;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::process::{Command, Output, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tempfile::TempDir;

const BIN: &str = env!("CARGO_BIN_EXE_ommd");
const CRED: &str = "sk-moda-test-credential-not-a-secret";
const MODELS_BODY: &str = r#"{"data":[{"id":"moda"}]}"#;
const MESSAGE_BODY: &str = r#"{"id":"msg_mock","type":"message","role":"assistant","model":"moda","content":[{"type":"text","text":"hello-from-mock"}],"stop_reason":"end_turn","usage":{"input_tokens":1,"output_tokens":1}}"#;

/// 假端點：/v1/models 與 /v1/messages 各回指定狀態碼；記錄收到的 x-api-key。
fn start_mock(models_status: u16, messages_status: u16) -> (u16, Arc<Mutex<Vec<String>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock");
    let port = listener.local_addr().unwrap().port();
    let keys = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&keys);
    std::thread::spawn(move || {
        for stream in listener.incoming().take(32) {
            let Ok(mut stream) = stream else { break };
            let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
            let head = read_request_head(&mut stream);
            let lower = head.to_lowercase();
            if let Some(k) = lower.lines().find_map(|l| l.strip_prefix("x-api-key:")) {
                seen.lock().unwrap().push(k.trim().to_string());
            }
            let line = head.lines().next().unwrap_or("");
            let (status, body) = if line.contains("/v1/models") {
                (models_status, MODELS_BODY)
            } else if line.contains("/v1/messages") {
                (messages_status, MESSAGE_BODY)
            } else {
                (404, r#"{"error":"not found"}"#)
            };
            let body = if status == 200 { body } else { r#"{"error":{"message":"invalid key"}}"# };
            let resp = format!(
                "HTTP/1.1 {status} X\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = stream.write_all(resp.as_bytes());
        }
    });
    (port, keys)
}

/// 讀到 header 結束與 content-length 指定的 body 為止，回傳 header 文字。
fn read_request_head(stream: &mut std::net::TcpStream) -> String {
    let mut buf = Vec::new();
    let mut tmp = [0u8; 8192];
    loop {
        match stream.read(&mut tmp) {
            Ok(0) | Err(_) => break,
            Ok(n) => buf.extend_from_slice(&tmp[..n]),
        }
        if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            let head = String::from_utf8_lossy(&buf[..pos]).to_lowercase();
            let len: usize = head
                .lines()
                .find_map(|l| l.strip_prefix("content-length:"))
                .and_then(|v| v.trim().parse().ok())
                .unwrap_or(0);
            if buf.len() >= pos + 4 + len {
                return String::from_utf8_lossy(&buf[..pos]).to_string();
            }
        }
    }
    String::from_utf8_lossy(&buf).to_string()
}

fn run(home: &TempDir, port: u16, args: &[&str], stdin: &str) -> Output {
    let mut child = Command::new(BIN)
        .args(args)
        .current_dir(home.path())
        .env("HOME", home.path())
        .env("OMMD_SESSIONS_DIR", home.path().join("sessions"))
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env_remove("OMMD_AUTH_TOKEN")
        .env_remove("OMMD_API_KEY")
        .env_remove("MODA_API_KEY")
        .env_remove("ANTHROPIC_AUTH_TOKEN")
        .env_remove("ANTHROPIC_API_KEY")
        .env("OMMD_MODEL", "moda")
        .env_remove("OMMD_SETTINGS_FILE")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn ommd");
    child.stdin.take().unwrap().write_all(stdin.as_bytes()).unwrap();
    child.wait_with_output().expect("wait ommd")
}

fn token_file(home: &TempDir) -> std::path::PathBuf {
    home.path().join(".ommd").join("token.json")
}

fn text(o: &Output) -> String {
    format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr))
}

/// AC-079-01：端點回 401／403 → 明確報錯、非零退出、不寫任何憑證檔。
#[test]
fn setup_token_rejected_credential_writes_nothing() {
    for status in [401, 403] {
        let home = TempDir::new().unwrap();
        let (port, keys) = start_mock(status, 200);
        let out = run(&home, port, &["setup-token"], &format!("{CRED}\n"));
        assert!(!out.status.success(), "status {status}: {}", text(&out));
        assert!(text(&out).contains("憑證無效"), "{}", text(&out));
        assert!(!text(&out).contains(CRED));
        assert!(!home.path().join(".ommd").exists());
        assert_eq!(keys.lock().unwrap().as_slice(), [CRED.to_lowercase()]);
    }
}

/// AC-079-02：端點 200 → exit 0、0600、檔內憑證與輸入一致、輸出不含憑證。
#[test]
fn setup_token_valid_credential_is_stored_0600() {
    let home = TempDir::new().unwrap();
    let (port, _) = start_mock(200, 200);
    let out = run(&home, port, &["setup-token"], &format!("  {CRED}\n"));
    assert!(out.status.success(), "{}", text(&out));
    assert!(!text(&out).contains(CRED));
    let path = token_file(&home);
    // 0600 僅 unix 有意義（Windows 無 POSIX 權限位元，D-040）。
    #[cfg(unix)]
    assert_eq!(std::fs::metadata(&path).unwrap().permissions().mode() & 0o777, 0o600);
    let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(v["token"], CRED);
}

/// 空 stdin 或 argv 帶憑證 → 非零退出、不寫檔（FR-079-01：不接受 argv）。
#[test]
fn setup_token_rejects_empty_stdin_and_argv() {
    let home = TempDir::new().unwrap();
    let (port, _) = start_mock(200, 200);
    assert!(!run(&home, port, &["setup-token"], "").status.success());
    assert!(!run(&home, port, &["setup-token", CRED], "").status.success());
    assert!(!home.path().join(".ommd").exists());
}

/// AC-079-03：無其他認證來源時 `-p` 以長效憑證認證並取得回覆。
#[test]
fn print_uses_stored_credential() {
    let home = TempDir::new().unwrap();
    let (port, keys) = start_mock(200, 200);
    assert!(run(&home, port, &["setup-token"], CRED).status.success());
    let out = run(&home, port, &["-p", "hi"], "");
    assert!(out.status.success(), "{}", text(&out));
    assert!(String::from_utf8_lossy(&out.stdout).contains("hello-from-mock"));
    assert!(keys.lock().unwrap().iter().all(|k| k == &CRED.to_lowercase()));
}

/// AC-079-04：端點對該憑證回 401（伺服器端撤銷）→ 失效訊息、非零退出。
#[test]
fn print_with_revoked_credential_reports_rerun_setup_token() {
    let home = TempDir::new().unwrap();
    let (port, _) = start_mock(200, 401);
    assert!(run(&home, port, &["setup-token"], CRED).status.success());
    let out = run(&home, port, &["-p", "hi"], "");
    assert!(!out.status.success());
    let all = text(&out);
    assert!(all.contains("憑證已失效") && all.contains("setup-token"), "{all}");
    assert!(!all.contains(CRED));
}

/// FR-079-05：`auth logout` 刪除本地憑證檔。
#[test]
fn auth_logout_removes_credential_file() {
    let home = TempDir::new().unwrap();
    let (port, _) = start_mock(200, 200);
    assert!(run(&home, port, &["setup-token"], CRED).status.success());
    assert!(run(&home, port, &["auth", "logout"], "").status.success());
    assert!(!token_file(&home).exists());
}
