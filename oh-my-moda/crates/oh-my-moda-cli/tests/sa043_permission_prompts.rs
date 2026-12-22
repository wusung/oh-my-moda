//! REQ-043（SA-043 Redo）：`--permission-prompts host|none`、舊值別名、`--permission-prompt-tool`。
//!
//! 黑箱：scripted mock Anthropic Messages API（127.0.0.1）＋ stdio MCP stub
//! `tests/fixtures/perm_mcp_server.py`（工具 `approve`）。模型先呼叫 Bash
//! `touch probe.txt`（cwd 內；default 模式需核准），再回最終文字。

use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const BIN: &str = env!("CARGO_BIN_EXE_ommd");
const PERM: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/perm_mcp_server.py");

fn mock(responses: Vec<String>) -> (u16, Arc<Mutex<Vec<String>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let bodies = Arc::new(Mutex::new(Vec::new()));
    let sink = Arc::clone(&bodies);
    std::thread::spawn(move || {
        // 只有非 GET 請求才取用下一個腳本回覆（GET /v1/models 不佔槽位）。
        let mut responses = responses.into_iter();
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
                let text = String::from_utf8_lossy(&buf).to_string();
                if let Some(pos) = text.find("\r\n\r\n") {
                    let cl = text[..pos]
                        .lines()
                        .find_map(|l| l.to_ascii_lowercase().strip_prefix("content-length:").map(|v| v.trim().parse::<usize>().unwrap_or(0)))
                        .unwrap_or(0);
                    if buf.len() >= pos + 4 + cl {
                        if buf.starts_with(b"GET ") {
                            // D-060：ommd 先打 GET /v1/models 取模型上限；回 404（＝清單沒有上限），不佔腳本回覆
                            let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\ncontent-type: application/json\r\ncontent-length: 2\r\nconnection: close\r\n\r\n{}");
                            let _ = stream.flush();
                            continue;
                        }
                        sink.lock().unwrap().push(String::from_utf8_lossy(&buf[pos + 4..]).to_string());
                        break;
                    }
                }
            }
            // D-060：ommd 先打 GET /v1_models 取模型上限；回 404，不佔腳本回覆
            if buf.starts_with(b"GET ") {
                let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\ncontent-type: application/json\r\ncontent-length: 2\r\nconnection: close\r\n\r\n{}");
                let _ = stream.flush();
                continue;
            }
            let body = responses.next().unwrap_or_else(|| text_response("(exhausted)"));
            let resp = format!(
                "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = stream.write_all(resp.as_bytes());
        }
    });
    (port, bodies)
}

fn message(content: serde_json::Value, stop: &str) -> String {
    serde_json::json!({"id": "msg_mock", "type": "message", "role": "assistant", "model": "mock",
        "content": content, "stop_reason": stop, "usage": {"input_tokens": 1, "output_tokens": 1}})
    .to_string()
}

fn text_response(text: &str) -> String {
    message(serde_json::json!([{"type": "text", "text": text}]), "end_turn")
}

fn touch_script() -> Vec<String> {
    vec![
        message(
            serde_json::json!([{"type": "tool_use", "id": "toolu_043", "name": "bash", "input": {"command": "touch probe.txt"}}]),
            "tool_use",
        ),
        text_response("SA043-FINAL"),
    ]
}

struct Run {
    out: Output,
    bodies: Vec<String>,
    work: tempfile::TempDir,
}

impl Run {
    fn stderr(&self) -> String {
        String::from_utf8_lossy(&self.out.stderr).to_string()
    }
    fn probe_exists(&self) -> bool {
        self.work.path().join("probe.txt").exists()
    }
    fn tool_result(&self) -> &str {
        self.bodies.get(1).map(String::as_str).unwrap_or_default()
    }
    fn perm_calls(&self) -> usize {
        std::fs::read_to_string(perm_log(self.work.path())).map(|s| s.lines().count()).unwrap_or(0)
    }
}

fn perm_log(work: &Path) -> PathBuf {
    work.join("perm.log")
}

/// `ommd -p` in an isolated cwd/HOME. `perm` = Some(behavior) writes an --mcp-config
/// with the `perm` stub server (PERM_BEHAVIOR=behavior).
fn run(flags: &[&str], perm: Option<&str>) -> Run {
    run_with_settings(flags, perm, None)
}

/// Like [`run`]; `settings` = Some(json) is passed via OMMD_SETTINGS_FILE.
fn run_with_settings(flags: &[&str], perm: Option<&str>, settings: Option<&str>) -> Run {
    let work = tempfile::tempdir().unwrap();
    let home = tempfile::tempdir().unwrap();
    let (port, bodies) = mock(touch_script());
    let mut cmd = Command::new(BIN);
    cmd.current_dir(work.path())
        .env("HOME", home.path())
        .env("OMMD_MEMORY_DIR", home.path().join("memory"))
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        // D-064：未設模型不送請求，測試需明設模型。
        .env("OMMD_MODEL", "moda")
        .env_remove("OMMD_API_KEY")
        .env_remove("MODA_API_KEY")
        .env_remove("OMMD_SETTINGS_FILE")
        .env_remove("OMMD_MANAGED_SETTINGS_FILE")
        .args(["-p", "touch the probe file"])
        .args(flags)
        .stdin(Stdio::null());
    if let Some(content) = settings {
        let path = home.path().join("settings.json");
        std::fs::write(&path, content).unwrap();
        cmd.env("OMMD_SETTINGS_FILE", path);
    }
    if let Some(behavior) = perm {
        let cfg = serde_json::json!({"mcpServers": {"perm": {"command": "python3", "args": ["-I", PERM], "env": {
            "PERM_LOG": perm_log(work.path()).to_str().unwrap(),
            "PERM_BEHAVIOR": behavior,
            "PERM_MESSAGE": "PERM-X-DENY"
        }}}});
        let path = home.path().join("mcp.json");
        std::fs::write(&path, cfg.to_string()).unwrap();
        cmd.arg("--mcp-config").arg(path);
    }
    let out = cmd.output().unwrap();
    let bodies = bodies.lock().unwrap().clone();
    Run { out, bodies, work }
}

#[test]
fn ac043_01_invalid_target_exits_1_listing_host_none() {
    let out = Command::new(BIN).args(["-p", "x", "--permission-prompts", "bogus"]).stdin(Stdio::null()).output().unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "stderr: {stderr}");
    assert!(stderr.contains("host") && stderr.contains("none"), "stderr: {stderr}");
}

#[test]
fn ac043_02_none_denies_automatically() {
    let r = run(&["--permission-prompts", "none"], None);
    assert!(r.out.status.success(), "stderr: {}", r.stderr());
    assert!(!r.probe_exists(), "none must not run the call");
    assert!(r.tool_result().contains("denied automatically"), "tool_result: {}", r.tool_result());
    assert!(r.tool_result().contains("\"is_error\":true"), "tool_result: {}", r.tool_result());
    assert!(!r.stderr().contains("deprecated"), "none must not print deprecation: {}", r.stderr());
}

/// `-p` 目前不套用 `--permission-mode`（D-057，另案修正），故以設定檔的對應模式驗證
/// （AC-043-03「或 ommd 對應模式」）。
#[test]
fn ac043_03_none_with_bypass_permissions_runs() {
    let mode = r#"{"permissions":{"mode":"bypassPermissions"}}"#;
    let r = run_with_settings(&["--permission-prompts", "none"], None, Some(mode));
    assert!(r.out.status.success(), "stderr: {}", r.stderr());
    assert!(r.probe_exists(), "mode already allows the call; stderr: {}", r.stderr());
}

#[test]
fn ac043_04_default_host_without_handler_denies_needs_approval() {
    let r = run(&[], None);
    assert!(r.out.status.success(), "stderr: {}", r.stderr());
    assert!(!r.probe_exists());
    assert!(r.tool_result().contains("needs approval"), "tool_result: {}", r.tool_result());
}

#[test]
fn ac043_05_prompt_tool_allow_runs_call() {
    let r = run(&["--permission-prompt-tool", "mcp__perm__approve"], Some("allow"));
    assert!(r.out.status.success(), "stderr: {}", r.stderr());
    assert!(r.probe_exists(), "allow must run the call; tool_result: {}", r.tool_result());
    assert_eq!(r.perm_calls(), 1);
    let call = std::fs::read_to_string(perm_log(r.work.path())).unwrap();
    assert!(call.contains("\"tool_name\": \"Bash\"") && call.contains("toolu_043"), "perm args: {call}");
}

#[test]
fn ac043_05_prompt_tool_deny_message_is_tool_result() {
    let r = run(&["--permission-prompt-tool", "mcp__perm__approve"], Some("deny"));
    assert!(r.out.status.success(), "stderr: {}", r.stderr());
    assert!(!r.probe_exists());
    assert!(r.tool_result().contains("PERM-X-DENY"), "tool_result: {}", r.tool_result());
}

#[test]
fn ac043_06_none_never_asks_prompt_tool() {
    let r = run(&["--permission-prompts", "none", "--permission-prompt-tool", "mcp__perm__approve"], Some("allow"));
    assert!(r.out.status.success(), "stderr: {}", r.stderr());
    assert!(!r.probe_exists());
    assert_eq!(r.perm_calls(), 0, "none must not consult the prompt tool");
    assert!(r.tool_result().contains("denied automatically"), "tool_result: {}", r.tool_result());
}

#[test]
fn prompt_tool_server_missing_from_mcp_config_exits_1() {
    let r = run(&["--permission-prompt-tool", "mcp__nope__approve"], None);
    assert_eq!(r.out.status.code(), Some(1), "stderr: {}", r.stderr());
    assert!(r.stderr().contains("nope"), "stderr: {}", r.stderr());
}

#[test]
fn ac043_07_help_drops_misleading_cc_mapping() {
    let out = Command::new(BIN).arg("--help").output().unwrap();
    let help = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success());
    assert!(!help.contains("deny ~ CC dontAsk") && !help.contains("~ CC bypassPermissions"), "{help}");
    assert!(help.contains("--permission-prompt-tool") && help.contains("host (default)"), "{help}");
}

#[test]
fn ac043_08_legacy_values_warn_with_replacement() {
    for (value, replacement) in [("deny", "--permission-prompts none"), ("user", "host"), ("auto", "--permission-mode bypassPermissions")] {
        let out = Command::new(BIN).args(["--permission-prompts", value, "--version"]).output().unwrap();
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(out.status.success(), "{value}: {stderr}");
        assert!(stderr.contains("deprecated") && stderr.contains(replacement), "{value}: {stderr}");
    }
    for value in ["host", "none"] {
        let out = Command::new(BIN).args(["--permission-prompts", value, "--version"]).output().unwrap();
        assert!(out.status.success());
        assert!(!String::from_utf8_lossy(&out.stderr).contains("deprecated"), "{value}");
    }
}

#[test]
fn ac043_08_legacy_deny_behaves_like_none() {
    let r = run(&["--permission-prompts", "deny"], None);
    assert!(r.out.status.success(), "stderr: {}", r.stderr());
    assert!(!r.probe_exists());
    assert!(r.tool_result().contains("denied automatically"), "tool_result: {}", r.tool_result());
}
