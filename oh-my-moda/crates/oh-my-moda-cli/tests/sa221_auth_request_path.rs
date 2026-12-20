//! REQ-221 Redo：模型請求路徑依 FR-221-08 優先序取得金鑰，且與 `auth status` 的 source 一致。
//!
//! 每個測試用獨立 tempdir HOME＋cwd，127.0.0.1 stub 只接受本測試隨機產生的金鑰 K
//! （其他金鑰回 401），並記錄每次請求的金鑰是否等於 K（不記值）。不讀任何真實金鑰檔。

use assert_cmd::Command;
use serde_json::Value;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::Path;
use std::sync::{Arc, Mutex};

/// 啟動只接受 `key` 的 stub；回傳 (port, 每次請求 x-api-key==key 的紀錄)。
fn start_stub(key: String) -> (u16, Arc<Mutex<Vec<bool>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind stub");
    let port = listener.local_addr().unwrap().port();
    let log = Arc::new(Mutex::new(Vec::new()));
    let log2 = log.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming().take(64) {
            let Ok(mut stream) = stream else { break };
            let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(10)));
            let mut buf = Vec::new();
            let mut tmp = [0u8; 8192];
            while let Ok(n) = stream.read(&mut tmp) {
                if n == 0 {
                    break;
                }
                buf.extend_from_slice(&tmp[..n]);
                let text = String::from_utf8_lossy(&buf).to_string();
                if let Some(pos) = text.find("\r\n\r\n") {
                    let len: usize = text[..pos]
                        .to_lowercase()
                        .lines()
                        .find_map(|l| l.strip_prefix("content-length:").map(|v| v.trim().to_string()))
                        .and_then(|v| v.parse().ok())
                        .unwrap_or(0);
                    if buf.len() >= pos + 4 + len {
                        break;
                    }
                }
            }
            // D-060：ommd 先打 GET /v1/models 取模型上限；回 404（＝清單沒有上限），不記錄
            if buf.starts_with(b"GET ") {
                let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\ncontent-type: application/json\r\ncontent-length: 2\r\nconnection: close\r\n\r\n{}");
                continue;
            }
            let head = String::from_utf8_lossy(&buf).to_lowercase();
            let ok = head.lines().any(|l| l.strip_prefix("x-api-key:").map(str::trim) == Some(key.to_lowercase().as_str()));
            log2.lock().unwrap().push(ok);
            let (status, body) = if ok {
                ("200 OK", serde_json::json!({"id":"msg","type":"message","role":"assistant","model":"stub",
                    "content":[{"type":"text","text":"STUB-OK"}],"stop_reason":"end_turn",
                    "usage":{"input_tokens":1,"output_tokens":1}}).to_string())
            } else {
                ("401 Unauthorized", r#"{"type":"error","error":{"type":"authentication_error","message":"stub"}}"#.to_string())
            };
            let resp = format!("HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}", body.len());
            let _ = stream.write_all(resp.as_bytes());
        }
    });
    (port, log)
}

fn random_key() -> String {
    format!("sa221-{}", uuid::Uuid::new_v4().simple())
}

struct Env {
    home: tempfile::TempDir,
    port: u16,
    log: Arc<Mutex<Vec<bool>>>,
    key: String,
}

impl Env {
    fn new() -> Self {
        let key = random_key();
        let (port, log) = start_stub(key.clone());
        Env { home: tempfile::tempdir().unwrap(), port, log, key }
    }

    fn cmd(&self, extra_env: &[(&str, &str)]) -> Command {
        let mut cmd = Command::cargo_bin("ommd").unwrap();
        cmd.current_dir(self.home.path())
            .env("HOME", self.home.path())
            .env("OMMD_BASE_URL", format!("http://127.0.0.1:{}", self.port));
        for v in [
            "OMMD_AUTH_TOKEN", "OMMD_API_KEY", "MODA_API_KEY", "OMMD_MODEL", "OMMD_SETTINGS_FILE",
            "ANTHROPIC_BASE_URL", "ANTHROPIC_AUTH_TOKEN", "ANTHROPIC_API_KEY", "ANTHROPIC_MODEL",
            "OMD_SETTINGS_FILE", "OMD_MANAGED_SETTINGS_FILE",
        ] {
            cmd.env_remove(v);
        }
        // D-064：未設模型時 -p 直接報錯，測試明確指定模型。
        cmd.env("OMMD_MODEL", "sa221-test-model");
        for (k, v) in extra_env {
            cmd.env(k, v);
        }
        cmd
    }

    fn login(&self, key: &str) {
        let out = self.cmd(&[]).args(["auth", "login", "--provider", "moda"]).write_stdin(format!("{key}\n")).output().unwrap();
        assert!(out.status.success(), "login: {}", String::from_utf8_lossy(&out.stderr));
    }

    /// `ommd -p`：回傳 (成功與否, stdout+stderr, 此次 stub 請求紀錄)。
    fn print(&self, extra_env: &[(&str, &str)]) -> (bool, String, Vec<bool>) {
        self.log.lock().unwrap().clear();
        let out = self.cmd(extra_env).args(["-p", "reply OK"]).output().unwrap();
        let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
        assert!(!text.contains(&self.key), "金鑰不得出現在輸出");
        (out.status.success(), text, self.log.lock().unwrap().clone())
    }

    fn status(&self, extra_env: &[(&str, &str)]) -> Value {
        let out = self.cmd(extra_env).args(["auth", "status", "--json"]).output().unwrap();
        assert!(out.status.success());
        serde_json::from_slice(&out.stdout).unwrap()
    }
}

#[test]
fn login_then_print_uses_credential_store_key() {
    // AC-221-03：登入後 `-p` 用憑證庫金鑰；憑證檔位於 ~/.ommd/.credentials.json（600／700）。
    let e = Env::new();
    e.login(&e.key);
    let path = e.home.path().join(".ommd").join(".credentials.json");
    assert!(path.is_file(), "憑證庫應在 ~/.ommd/.credentials.json");
    assert!(!e.home.path().join(".moda").join("auth.json").exists());
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = |p: &Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode(&path), 0o600);
        assert_eq!(mode(path.parent().unwrap()), 0o700);
    }
    let (ok, text, log) = e.print(&[]);
    assert!(ok && text.contains("STUB-OK"), "-p 應成功：{text}");
    assert_eq!(log, vec![true]);
    let s = e.status(&[]);
    assert_eq!((s["loggedIn"].as_bool(), s["activeProvider"].as_str(), s["source"].as_str()), (Some(true), Some("moda"), Some("credential-store")));
}

#[test]
fn credential_store_beats_env_and_status_matches() {
    // AC-221-04(a)：憑證庫 K＋OMMD_API_KEY=invalid → 請求用 K 成功；status 報 credential-store。
    let e = Env::new();
    e.login(&e.key);
    let bad = [("OMMD_API_KEY", "sa221-invalid")];
    let (ok, text, log) = e.print(&bad);
    assert!(ok, "-p 應成功：{text}");
    assert_eq!(log, vec![true]);
    assert_eq!(e.status(&bad)["source"], "credential-store");
}

#[test]
fn settings_providers_api_key_beats_store_and_status_matches() {
    // AC-221-04(b)：settings providers.moda.apiKey=invalid＋憑證庫 K → 請求失敗（送出設定檔金鑰），
    // status source 以 config: 開頭。
    let e = Env::new();
    e.login(&e.key);
    let dir = e.home.path().join(".claude");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("settings.json"), r#"{"providers":{"moda":{"apiKey":"sa221-invalid"}}}"#).unwrap();
    let (ok, _, log) = e.print(&[]);
    assert!(!ok);
    assert_eq!(log, vec![false]);
    assert!(e.status(&[])["source"].as_str().unwrap().starts_with("config:"));
}

#[test]
fn relogin_updates_and_logout_invalidates() {
    // AC-221-05／06：無效金鑰登入 → 失敗；有效金鑰再登入 → 成功；登出 → 失敗並提示 auth login。
    let e = Env::new();
    e.login("sa221-invalid");
    let (ok, _, log) = e.print(&[]);
    assert!(!ok && log == vec![false]);
    e.login(&e.key);
    assert!(e.print(&[]).0);
    let out = e.cmd(&[]).args(["auth", "logout"]).output().unwrap();
    assert!(out.status.success());
    let (ok, text, log) = e.print(&[]);
    assert!(!ok && log.is_empty(), "登出後不應送出請求：{text}");
    assert!(text.contains("ommd auth login"), "應提示 ommd auth login：{text}");
    assert_eq!(e.status(&[])["loggedIn"], false);
}

#[test]
fn no_key_error_hints_auth_login() {
    // AC-221-02：沒有任何金鑰 → `-p` exit≠0 並提示 `ommd auth login`。
    let e = Env::new();
    let (ok, text, log) = e.print(&[]);
    assert!(!ok && log.is_empty());
    assert!(text.contains("ommd auth login"), "{text}");
}

#[test]
fn legacy_store_is_read_and_migrated() {
    // FR-221-09：舊 ~/.moda/auth.json 仍可用；下一次開啟憑證庫時遷移到 ~/.ommd/.credentials.json。
    let e = Env::new();
    let legacy = e.home.path().join(".moda");
    std::fs::create_dir_all(&legacy).unwrap();
    let body = serde_json::json!({"version":1,"credentials":[{"provider":"moda","method":"ApiKey","created_at":"2026-12-20T00:00:00Z","value":e.key}]});
    std::fs::write(legacy.join("auth.json"), body.to_string()).unwrap();
    let (ok, text, _) = e.print(&[]);
    assert!(ok, "舊憑證庫應可用：{text}");
    assert_eq!(e.status(&[])["source"], "credential-store");
    assert!(e.home.path().join(".ommd").join(".credentials.json").is_file());
    assert!(!legacy.join("auth.json").exists());
}
