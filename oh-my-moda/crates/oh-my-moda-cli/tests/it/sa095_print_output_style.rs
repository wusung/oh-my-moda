//! SA-095 / REQ-075 FR-075-07：`ommd -p "/output-style …"` 在本地處理，不送模型。
//! 假端點記錄每個請求；測試只用 127.0.0.1 假端點與隔離 HOME／工作目錄。

use std::io::{Read, Write};
use std::net::TcpListener;
use std::process::{Command, Output, Stdio};
use std::sync::{Arc, Mutex};
use tempfile::TempDir;

const BIN: &str = env!("CARGO_BIN_EXE_ommd");

/// 記錄請求內容並回固定文字的假 Messages API。
fn start_recording_mock() -> (u16, Arc<Mutex<Vec<String>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock");
    let port = listener.local_addr().unwrap().port();
    let requests = Arc::new(Mutex::new(Vec::new()));
    let reqs = Arc::clone(&requests);
    std::thread::spawn(move || {
        for stream in listener.incoming().take(16) {
            let Ok(mut stream) = stream else { break };
            let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(5)));
            let mut buf = Vec::new();
            let mut tmp = [0u8; 8192];
            loop {
                match stream.read(&mut tmp) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => {
                        buf.extend_from_slice(&tmp[..n]);
                        let text = String::from_utf8_lossy(&buf).to_string();
                        if let Some(pos) = text.find("\r\n\r\n") {
                            let len: usize = text[..pos]
                                .to_ascii_lowercase()
                                .lines()
                                .find_map(|l| l.strip_prefix("content-length:").map(|v| v.trim().parse().unwrap_or(0)))
                                .unwrap_or(0);
                            if buf.len() >= pos + 4 + len {
                                break;
                            }
                        }
                    }
                }
            }
            reqs.lock().unwrap().push(String::from_utf8_lossy(&buf).to_string());
            let body = r#"{"id":"msg_mock","type":"message","role":"assistant","model":"mock","content":[{"type":"text","text":"MOCK-REPLY"}],"stop_reason":"end_turn","usage":{"input_tokens":1,"output_tokens":1}}"#;
            let resp = format!(
                "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
                body.len(),
                body
            );
            let _ = stream.write_all(resp.as_bytes());
        }
    });
    (port, requests)
}

fn run_print(cwd: &TempDir, home: &TempDir, port: u16, prompt: &str) -> Output {
    Command::new(BIN)
        .args(["-p", prompt])
        .current_dir(cwd.path())
        .env("HOME", home.path())
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_API_KEY", "test-dummy")
        .env("OMMD_MODEL", "mock-model")
        .env_remove("OMMD_AUTH_TOKEN")
        .env_remove("OMMD_SETTINGS_FILE")
        .env_remove("ANTHROPIC_BASE_URL")
        .env_remove("ANTHROPIC_AUTH_TOKEN")
        .env_remove("ANTHROPIC_API_KEY")
        .env_remove("OMD_SETTINGS_FILE")
        .env_remove("OMD_MANAGED_SETTINGS_FILE")
        .stdin(Stdio::null())
        .output()
        .expect("run ommd")
}

fn dirs() -> (TempDir, TempDir) {
    (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap())
}

fn local_settings(cwd: &TempDir) -> Option<serde_json::Value> {
    let content = std::fs::read_to_string(cwd.path().join(".claude/settings.local.json")).ok()?;
    serde_json::from_str(&content).ok()
}

#[test]
fn print_output_style_sets_style_locally_without_model_call() {
    let (cwd, home) = dirs();
    let (port, requests) = start_recording_mock();
    let out = run_print(&cwd, &home, port, "/output-style concise");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "exit {:?}, stderr: {}", out.status, String::from_utf8_lossy(&out.stderr));
    assert!(stdout.contains("Concise"), "stdout should confirm style: {stdout}");
    assert!(requests.lock().unwrap().is_empty(), "model must not be called");
    let settings = local_settings(&cwd).expect("settings.local.json written");
    assert_eq!(settings["outputStyle"], "Concise");
}

#[test]
fn print_output_style_preserves_other_local_settings() {
    let (cwd, home) = dirs();
    std::fs::create_dir_all(cwd.path().join(".claude")).unwrap();
    std::fs::write(cwd.path().join(".claude/settings.local.json"), r#"{"keep":1,"outputStyle":"Default"}"#).unwrap();
    let (port, requests) = start_recording_mock();
    let out = run_print(&cwd, &home, port, "  /output-style EXPLANATORY  ");
    assert!(out.status.success());
    assert!(requests.lock().unwrap().is_empty(), "model must not be called");
    let settings = local_settings(&cwd).unwrap();
    assert_eq!(settings["outputStyle"], "Explanatory");
    assert_eq!(settings["keep"], 1);
}

#[test]
fn print_output_style_unknown_style_exits_1() {
    let (cwd, home) = dirs();
    let (port, requests) = start_recording_mock();
    let out = run_print(&cwd, &home, port, "/output-style nosuchstyle");
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("Unknown output style: nosuchstyle"));
    assert!(requests.lock().unwrap().is_empty(), "model must not be called");
    assert!(local_settings(&cwd).is_none(), "settings must not be written");
}

#[test]
fn print_output_style_without_arg_lists_styles() {
    let (cwd, home) = dirs();
    let (port, requests) = start_recording_mock();
    let out = run_print(&cwd, &home, port, "/output-style");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success());
    for name in ["Default", "Proactive", "Concise", "Explanatory", "Learning"] {
        assert!(stdout.contains(name), "missing {name} in: {stdout}");
    }
    assert!(requests.lock().unwrap().is_empty(), "model must not be called");
    assert!(local_settings(&cwd).is_none());
}

#[test]
fn print_other_prompt_still_reaches_model() {
    let (cwd, home) = dirs();
    let (port, requests) = start_recording_mock();
    let out = run_print(&cwd, &home, port, "/output-styles-are-not-a-command hello");
    assert!(out.status.success(), "stderr: {}", String::from_utf8_lossy(&out.stderr));
    assert!(String::from_utf8_lossy(&out.stdout).contains("MOCK-REPLY"));
    assert!(!requests.lock().unwrap().is_empty(), "non-command prompt must reach the model");
}

fn write_custom_style(cwd: &TempDir, file: &str, name: &str) {
    std::fs::create_dir_all(cwd.path().join(".claude/output-styles")).unwrap();
    std::fs::write(
        cwd.path().join(format!(".claude/output-styles/{file}")),
        format!("---name: {name}\n---\ncustom {name} content\n"),
    )
    .unwrap();
}

#[test]
fn print_output_style_custom_style_not_listed() {
    let (cwd, home) = dirs();
    write_custom_style(&cwd, "Terse.md", "Terse");
    let (port, requests) = start_recording_mock();
    let out = run_print(&cwd, &home, port, "/output-style");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success());
    for name in ["Default", "Proactive", "Concise", "Explanatory", "Learning"] {
        assert!(stdout.contains(name), "missing {name} in: {stdout}");
    }
    assert!(!stdout.contains("Terse"), "custom style must not be listed: {stdout}");
    assert!(requests.lock().unwrap().is_empty(), "model must not be called");
    assert!(local_settings(&cwd).is_none());
}

#[test]
fn print_output_style_custom_style_rejected_rc1() {
    let (cwd, home) = dirs();
    write_custom_style(&cwd, "Terse.md", "Terse");
    let (port, requests) = start_recording_mock();
    let out = run_print(&cwd, &home, port, "/output-style terse");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(1));
    assert!(stderr.contains("'Terse' is a custom style"), "stderr: {stderr}");
    assert!(requests.lock().unwrap().is_empty(), "model must not be called");
    assert!(local_settings(&cwd).is_none(), "settings must not be written");

    // 同一目錄再執行內建風格：對照組，應成功並寫入設定。
    let out = run_print(&cwd, &home, port, "/output-style concise");
    assert!(out.status.success(), "stderr: {}", String::from_utf8_lossy(&out.stderr));
    let settings = local_settings(&cwd).expect("settings.local.json written");
    assert_eq!(settings["outputStyle"], "Concise");
}

#[test]
fn print_output_style_unknown_is_not_custom() {
    let (cwd, home) = dirs();
    write_custom_style(&cwd, "Terse.md", "Terse");
    let (port, requests) = start_recording_mock();
    let out = run_print(&cwd, &home, port, "/output-style nosuch");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(1));
    assert!(stderr.contains("Unknown output style: nosuch"), "stderr: {stderr}");
    assert!(!stderr.contains("custom style"), "stderr must not say custom style: {stderr}");
    assert!(requests.lock().unwrap().is_empty(), "model must not be called");
    assert!(local_settings(&cwd).is_none(), "settings must not be written");
}

#[test]
fn print_output_style_custom_same_name_as_builtin() {
    let (cwd, home) = dirs();
    write_custom_style(&cwd, "Concise.md", "Concise");
    let (port, requests) = start_recording_mock();
    let out = run_print(&cwd, &home, port, "/output-style");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success());
    assert_eq!(stdout.matches("Concise").count(), 1, "Concise must appear exactly once in: {stdout}");
    assert!(requests.lock().unwrap().is_empty(), "model must not be called");

    let out = run_print(&cwd, &home, port, "/output-style Concise");
    assert!(out.status.success(), "stderr: {}", String::from_utf8_lossy(&out.stderr));
    let settings = local_settings(&cwd).expect("settings.local.json written");
    assert_eq!(settings["outputStyle"], "Concise");
}
