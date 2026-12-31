//! D-230 / REQ-322：`/permissions add` 不得寫進沙箱命令期間暫放的版控
//! `ommd.json`（佔位檔），預設寫專案本機層 `.claude/settings.local.json`。
//! 不需要模型（slash 指令在本地處理），帶假端點僅避免 ommd 啟動時
//! 嘗試連線模型。
#![cfg(target_os = "linux")]

use std::io::{Read, Write};
use std::net::TcpListener;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use tempfile::TempDir;

const BIN: &str = env!("CARGO_BIN_EXE_ommd");

/// 記錄請求並回固定文字的假 Messages API（僅為避免 ommd 啟動連模型）。
fn start_recording_mock() -> (u16, Arc<Mutex<Vec<String>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock");
    let port = listener.local_addr().unwrap().port();
    let requests = Arc::new(Mutex::new(Vec::new()));
    let reqs = Arc::clone(&requests);
    std::thread::spawn(move || {
        for stream in listener.incoming().take(8) {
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

fn run_permissions(
    cwd: &TempDir,
    home: &TempDir,
    port: u16,
    args: &[&str],
    env_extra: &[(&str, &str)],
) -> std::process::Output {
    let mut cmd = Command::new(BIN);
    cmd.args(["-p"])
        .args(args)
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
        .stdin(Stdio::null());
    for (k, v) in env_extra {
        cmd.env(k, v);
    }
    cmd.output().expect("run ommd")
}

fn dirs() -> (TempDir, TempDir) {
    (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap())
}

#[test]
fn permissions_add_writes_local_not_ommd_placeholder() {
    let (cwd, home) = dirs();
    std::fs::create_dir_all(cwd.path()).unwrap();
    // 沙箱佔位：內容為 JSON_MARK，不應被選為寫入目標
    std::fs::write(cwd.path().join("ommd.json"), b"{}\n \n  \n").unwrap();
    let (port, requests) = start_recording_mock();
    let out = run_permissions(&cwd, &home, port, &["/permissions add allow Read(*)"], &[]);
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.contains("settings.local.json"),
        "應寫入 settings.local.json，stdout: {stdout}"
    );
    // ommd.json 不變（仍是佔位）
    assert_eq!(
        std::fs::read_to_string(cwd.path().join("ommd.json")).unwrap(),
        "{}\n \n  \n"
    );
    // settings.local.json 含規則
    let local = std::fs::read_to_string(cwd.path().join(".claude/settings.local.json")).unwrap();
    assert!(local.contains("Read(*)"), "local: {local}");
    // 不送模型
    assert!(requests.lock().unwrap().is_empty(), "model must not be called");
}

#[test]
fn permissions_add_writes_local_not_project_settings() {
    let (cwd, home) = dirs();
    std::fs::create_dir_all(cwd.path().join(".claude")).unwrap();
    std::fs::write(cwd.path().join("ommd.json"), b"{}\n \n  \n").unwrap(); // 佔位
    std::fs::write(
        cwd.path().join(".claude/settings.json"),
        r#"{"model":{"name":"keep-me"}}"#,
    )
    .unwrap();
    let (port, _) = start_recording_mock();
    let out = run_permissions(&cwd, &home, port, &["/permissions add allow Read(*)"], &[]);
    assert!(out.status.success());
    // .claude/settings.json（版控）不變
    assert_eq!(
        std::fs::read_to_string(cwd.path().join(".claude/settings.json")).unwrap(),
        r#"{"model":{"name":"keep-me"}}"#
    );
    // settings.local.json 含規則
    let local = std::fs::read_to_string(cwd.path().join(".claude/settings.local.json")).unwrap();
    assert!(local.contains("Read(*)"));
}

#[test]
fn permissions_add_uses_ommd_settings_file() {
    let (cwd, home) = dirs();
    let target = home.path().join("custom.json");
    std::fs::create_dir_all(home.path()).unwrap();
    std::fs::write(&target, "{}").unwrap();
    let (port, _) = start_recording_mock();
    let out = run_permissions(
        &cwd,
        &home,
        port,
        &["/permissions add allow Read(*)"],
        &[("OMMD_SETTINGS_FILE", target.to_str().unwrap())],
    );
    assert!(out.status.success());
    let custom = std::fs::read_to_string(&target).unwrap();
    assert!(custom.contains("Read(*)"));
    // cwd 下不建立 settings.local.json
    assert!(!cwd.path().join(".claude/settings.local.json").exists());
}

#[test]
fn permissions_add_refuses_symlink_target() {
    let (cwd, home) = dirs();
    std::fs::create_dir_all(cwd.path().join(".claude")).unwrap();
    let real = cwd.path().join(".claude/settings.local.json.real");
    std::fs::write(&real, "{}").unwrap();
    let link = cwd.path().join(".claude/settings.local.json");
    std::os::unix::fs::symlink(&real, &link).unwrap();
    let (port, _) = start_recording_mock();
    let out = run_permissions(&cwd, &home, port, &["/permissions add allow Read(*)"], &[]);
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        !stdout.contains("Read(*)"),
        "符號連結不得寫入，stdout: {stdout}"
    );
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("符號連結"),
        "應拒絕符號連結，stderr: {stderr}"
    );
    // 真實檔不變
    assert_eq!(std::fs::read_to_string(&real).unwrap(), "{}");
}
