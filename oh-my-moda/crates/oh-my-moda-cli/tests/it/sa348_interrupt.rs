//! SA-348（REQ-311 批次 1b，E10）：`Interrupt` 的外掛 hook 會執行。以實際 `ommd --print` 二進位、127.0.0.1 stub 執行，
//! stub 第一次回 Bash tool_use，之後的請求掛住，使 turn 停在進行中，再以 SIGINT 中斷（與 sa118_interrupt 相同的管道）。
#![cfg(unix)]

use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

const BIN: &str = env!("CARGO_BIN_EXE_ommd");

struct Fixture {
    _root: tempfile::TempDir,
    home: PathBuf,
    work: PathBuf,
    interrupt_dir: PathBuf,
    payload: PathBuf,
    plugin: PathBuf,
}

fn fixture() -> Fixture {
    let root = tempfile::Builder::new().prefix("ommd-sa348-int-").tempdir().unwrap();
    let home = root.path().join("home");
    let work = root.path().join("work");
    std::fs::create_dir_all(home.join(".claude")).unwrap();
    std::fs::create_dir_all(&work).unwrap();
    let payload = root.path().join("plugin-interrupt.json");
    let plugin = root.path().join("plugin");
    std::fs::create_dir_all(plugin.join(".claude-plugin")).unwrap();
    std::fs::create_dir_all(plugin.join("hooks")).unwrap();
    std::fs::write(plugin.join(".claude-plugin/plugin.json"), r#"{"name":"e10-interrupt"}"#).unwrap();
    let hooks = serde_json::json!({"hooks": {"Interrupt": [{"matcher": "*", "hooks": [
        {"type": "command", "command": format!("cat > {}", payload.display())}
    ]}]}});
    std::fs::write(plugin.join("hooks/hooks.json"), hooks.to_string()).unwrap();
    let interrupt_dir = root.path().join("interrupts");
    Fixture { _root: root, home, work, interrupt_dir, payload, plugin }
}

/// 回傳是否為 GET（D-060：ommd 先打 GET /v1/models）。
fn read_request(stream: &mut std::net::TcpStream) -> bool {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let mut buf = Vec::new();
    let mut tmp = [0u8; 8192];
    while let Ok(n) = stream.read(&mut tmp) {
        if n == 0 {
            break;
        }
        buf.extend_from_slice(&tmp[..n]);
        let text = String::from_utf8_lossy(&buf).into_owned();
        if let Some(pos) = text.find("\r\n\r\n") {
            let cl = text[..pos]
                .lines()
                .find_map(|l| l.to_ascii_lowercase().strip_prefix("content-length:").map(|v| v.trim().to_string()))
                .and_then(|v| v.parse::<usize>().ok())
                .unwrap_or(0);
            if buf.len() >= pos + 4 + cl {
                break;
            }
        }
    }
    buf.starts_with(b"GET ")
}

/// 第 1 個模型請求回 Bash tool_use（`sleep 5`），之後的請求掛住。
fn start_stub() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let body = serde_json::json!({
        "id": "msg_stub", "type": "message", "role": "assistant", "model": "stub",
        "content": [{"type": "tool_use", "id": "toolu_1", "name": "bash", "input": {"command": "sleep 5"}}],
        "stop_reason": "tool_use", "usage": {"input_tokens": 1, "output_tokens": 1}
    })
    .to_string();
    std::thread::spawn(move || {
        let mut held = Vec::new();
        let mut posts = 0usize;
        for stream in listener.incoming().take(10) {
            let Ok(mut stream) = stream else { break };
            if read_request(&mut stream) {
                let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\ncontent-type: application/json\r\ncontent-length: 2\r\nconnection: close\r\n\r\n{}");
                continue;
            }
            posts += 1;
            if posts == 1 {
                let resp = format!(
                    "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
                    body.len(),
                    body
                );
                let _ = stream.write_all(resp.as_bytes());
            } else {
                held.push(stream);
            }
        }
        std::thread::sleep(Duration::from_secs(30));
    });
    port
}

fn ommd(fx: &Fixture, port: u16) -> Command {
    let mut cmd = Command::new(BIN);
    cmd.current_dir(&fx.work)
        .env("HOME", &fx.home)
        .env("OMMD_MEMORY_DIR", fx.home.join("memory"))
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_MODEL", "moda")
        .env("OMMD_INTERRUPT_DIR", &fx.interrupt_dir)
        .env("OMMD_TRUST_WORKSPACE", "1")
        .env_remove("OMMD_API_KEY")
        .env_remove("MODA_API_KEY")
        .env_remove("OMMD_SETTINGS_FILE")
        .env_remove("OMMD_SESSION_ID")
        .env_remove("OMMD_TURN_TIMEOUT_SECS")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    cmd
}

fn wait_running(dir: &std::path::Path) {
    let start = Instant::now();
    loop {
        if let Ok(entries) = std::fs::read_dir(dir) {
            if entries.flatten().any(|e| e.file_name().to_string_lossy().ends_with(".running")) {
                return;
            }
        }
        assert!(start.elapsed() < Duration::from_secs(20), "turn registration never appeared");
        std::thread::sleep(Duration::from_millis(50));
    }
}

fn wait_exit(mut child: Child, limit: Duration) -> std::process::Output {
    let start = Instant::now();
    while child.try_wait().unwrap().is_none() {
        if start.elapsed() > limit {
            let _ = child.kill();
            let _ = child.wait();
            panic!("ommd did not finish within {limit:?}");
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    child.wait_with_output().unwrap()
}

/// E10：SIGINT 中斷 turn，外掛的 Interrupt hook 執行，收到 source=person、channel=signal 的 payload。
#[test]
fn e10_plugin_interrupt_hook_runs_on_sigint() {
    let fx = fixture();
    let port = start_stub();
    let mut cmd = ommd(&fx, port);
    cmd.args(["--plugin-dir", fx.plugin.to_str().unwrap(), "--permission-prompts", "auto", "--print", "run the command"]);
    let child = cmd.spawn().expect("spawn ommd");
    wait_running(&fx.interrupt_dir);
    std::thread::sleep(Duration::from_millis(300));
    unsafe { libc::kill(child.id() as libc::pid_t, libc::SIGINT) };
    let out = wait_exit(child, Duration::from_secs(20));
    assert!(!out.status.success(), "中斷後的 -p 執行不可回報成功");
    let text = std::fs::read_to_string(&fx.payload).expect("外掛的 Interrupt hook 應執行");
    let p: serde_json::Value = serde_json::from_str(&text).expect("payload json");
    assert_eq!(p["hook_event_name"], "Interrupt");
    assert_eq!(p["source"]["type"], "person");
    assert_eq!(p["source"]["channel"], "signal");
}
