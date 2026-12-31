//! D-080：`tool_result` 對「未核准／被停用／被政策拒絕／真的未設定」的專案 MCP server
//! 給出不同訊息，不再一律回 `MCP server '<name>' is not configured; pass --mcp-config ...`。
//!
//! 每個情境以 `ommd -p`、127.0.0.1 假模型與隔離 HOME 執行，模型呼叫內建的
//! `ReadMcpResourceTool`，伺服器參數指向被拒絕的 MCP 伺服器名稱。另設一個正常的
//! 假 stdio 伺服器讓 `ReadMcpResourceTool` 被提供給模型（`tools()` 需至少一台連線伺服器）。
//!
//! 工具結果的錯誤文字來自 `McpSession::check_server`（`crates/oh-my-moda-agent/src/tool/mcp/mod.rs`）：
//! - 未核准：`MCP server '<name>' is not approved: ... /mcp ... enabledMcpjsonServers`
//! - 被停用：`MCP server '<name>' is disabled (disabledMcpjsonServers): ...`
//! - 被政策拒絕：`MCP server '<name>' is blocked by policy (deniedMcpServers): ...`
//! - 真的未設定：`MCP server '<name>' is not configured; pass --mcp-config <file> listing it to enable it`
#![cfg(unix)]

use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const BIN: &str = env!("CARGO_BIN_EXE_ommd");
const FAKE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../oh-my-moda-mcp/tests/fixtures/fake_mcp_server.py"
);

/// 一個沙盒：隔離的工作目錄與 HOME，可寫入 `.mcp.json` 與使用者層設定。
struct Sandbox {
    work: tempfile::TempDir,
    home: tempfile::TempDir,
    memory: tempfile::TempDir,
}

impl Sandbox {
    fn new() -> Self {
        let s = Self {
            work: tempfile::tempdir().unwrap(),
            home: tempfile::tempdir().unwrap(),
            memory: tempfile::tempdir().unwrap(),
        };
        std::fs::create_dir_all(s.work.path().join(".claude")).unwrap();
        s
    }

    fn cwd(&self) -> PathBuf {
        self.work.path().canonicalize().unwrap()
    }

    fn spawn_log(&self, tag: &str) -> PathBuf {
        self.cwd().join(format!("spawn-{tag}.log"))
    }

    fn command(&self) -> Command {
        let mut cmd = Command::new(BIN);
        cmd.current_dir(self.cwd())
            .env("HOME", self.home.path())
            .env("OMMD_MEMORY_DIR", self.memory.path())
            .env("OMMD_AUTH_TOKEN", "test-fake-token")
            .env("OMMD_MODEL", "moda")
            .env_remove("OMMD_API_KEY")
            .env_remove("MODA_API_KEY")
            .env_remove("OMMD_SETTINGS_FILE")
            .env_remove("OMMD_SETTING_SOURCES")
            .env_remove("OMMD_MANAGED_SETTINGS_FILE")
            .stdin(Stdio::null());
        cmd
    }

    /// 假 stdio MCP 伺服器定義，啟動時寫入 `spawn-<tag>.log`。
    fn server(&self, tag: &str) -> Value {
        json!({
            "command": "python3",
            "args": ["-I", FAKE],
            "env": {"FAKE_MCP_SPAWN_LOG": self.spawn_log(tag).to_str().unwrap()}
        })
    }

    fn write_project(&self, servers: Value) {
        std::fs::write(
            self.cwd().join(".mcp.json"),
            json!({"mcpServers": servers}).to_string(),
        )
        .unwrap();
    }

    /// 使用者層設定（`~/.ommd/settings.json`；D-137：專案內不能核准）。
    fn write_user_settings(&self, settings: Value) {
        let dir = self.home.path().join(".ommd");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("settings.json"), settings.to_string()).unwrap();
    }

    /// `ommd -p`：模型依序呼叫 `ReadMcpResourceTool`，伺服器參數為 `servers`。
    fn run_print(&self, servers: &[&str], extra: &[&str]) -> Session {
        let mut script: Vec<String> = servers
            .iter()
            .map(|s| resource_tool(json!({"server": s, "uri": "mem://x"})))
            .collect();
        script.push(text_response("D080-DONE"));
        let requests = Arc::new(Mutex::new(Vec::new()));
        let port = start_mock(script, requests.clone());
        let output = self
            .command()
            .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
            .args(["-p", "call ReadMcpResourceTool", "--permission-prompts", "auto"])
            .args(extra)
            .output()
            .unwrap();
        let requests = requests.lock().unwrap().join("\n");
        Session { output, requests }
    }
}

struct Session {
    output: Output,
    requests: String,
}

impl Session {
    fn stderr(&self) -> String {
        String::from_utf8_lossy(&self.output.stderr).into_owned()
    }

    /// 該伺服器的 tool_result 錯誤文字；沒有就是空字串。
    fn refusal(&self, server: &str) -> &str {
        let after = self.requests.split(&format!("MCP server '{server}' ")).nth(1).unwrap_or_default();
        after.split('"').next().unwrap_or_default()
    }

    /// 錯誤文字要含 `needles` 的每一項。
    fn assert_refused(&self, server: &str, needles: &[&str]) {
        let text = self.refusal(server);
        assert!(needles.iter().all(|n| text.contains(n)), "{server} 要含 {needles:?}：{text:?}\n{}", self.requests);
    }

    fn assert_ok(&self) {
        let stdout = String::from_utf8_lossy(&self.output.stdout);
        assert!(
            self.output.status.success() && stdout.contains("D080-DONE"),
            "stdout: {stdout}\nstderr: {}",
            self.stderr()
        );
    }
}

fn start_mock(responses: Vec<String>, seen: Arc<Mutex<Vec<String>>>) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        let mut idx = 0;
        for stream in listener.incoming().take(16) {
            let Ok(mut stream) = stream else { break };
            let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
            let body = read_request(&mut stream);
            let is_messages = body.contains("\"messages\"");
            seen.lock().unwrap().push(body);
            let reply = if is_messages {
                idx += 1;
                responses
                    .get(idx - 1)
                    .cloned()
                    .unwrap_or_else(|| text_response("D080-DONE"))
            } else {
                text_response("ok")
            };
            let resp = format!(
                "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
                reply.len(),
                reply
            );
            let _ = stream.write_all(resp.as_bytes());
        }
    });
    port
}

fn read_request(stream: &mut std::net::TcpStream) -> String {
    let mut buf = Vec::new();
    let mut tmp = [0u8; 8192];
    loop {
        match stream.read(&mut tmp) {
            Ok(0) | Err(_) => break,
            Ok(n) => buf.extend_from_slice(&tmp[..n]),
        }
        let text = String::from_utf8_lossy(&buf).to_string();
        let Some(head_end) = text.find("\r\n\r\n") else { continue };
        let len = text[..head_end]
            .lines()
            .find_map(|l| {
                l.to_ascii_lowercase()
                    .strip_prefix("content-length:")
                    .map(|v| v.trim().parse().unwrap_or(0))
            })
            .unwrap_or(0usize);
        if buf.len() >= head_end + 4 + len {
            return text[head_end + 4..].to_string();
        }
    }
    String::from_utf8_lossy(&buf).into_owned()
}

fn resource_tool(input: Value) -> String {
    json!({
        "id": "msg_mock",
        "type": "message",
        "role": "assistant",
        "model": "mock",
        "content": [{"type": "tool_use", "id": "toolu_d080", "name": "ReadMcpResourceTool", "input": input}],
        "stop_reason": "tool_use",
        "usage": {"input_tokens": 1, "output_tokens": 1}
    })
    .to_string()
}

fn text_response(text: &str) -> String {
    json!({
        "id": "msg_mock",
        "type": "message",
        "role": "assistant",
        "model": "mock",
        "content": [{"type": "text", "text": text}],
        "stop_reason": "end_turn",
        "usage": {"input_tokens": 1, "output_tokens": 1}
    })
    .to_string()
}

/// 專案伺服器未核准。
#[test]
fn unapproved_server_shows_approval_message() {
    let sb = Sandbox::new();
    sb.write_project(json!({"ok": sb.server("ok"), "pend": sb.server("pend")}));
    sb.write_user_settings(json!({"enabledMcpjsonServers": ["ok"]}));
    let s = sb.run_print(&["ok", "pend"], &[]);
    s.assert_ok();
    s.assert_refused("pend", &["is not approved", "/mcp", "enabledMcpjsonServers"]);
    assert_eq!(s.refusal("ok"), "", "已核准的伺服器不得被拒絕");
    assert!(sb.spawn_log("ok").exists() && !sb.spawn_log("pend").exists());
}

/// 專案伺服器列在 `disabledMcpjsonServers`。
#[test]
fn disabled_server_shows_disabled_message() {
    let sb = Sandbox::new();
    sb.write_project(json!({"on": sb.server("on"), "off": sb.server("off")}));
    sb.write_user_settings(json!({"enableAllProjectMcpServers": true, "disabledMcpjsonServers": ["off"]}));
    let s = sb.run_print(&["on", "off"], &[]);
    s.assert_ok();
    s.assert_refused("off", &["is disabled", "disabledMcpjsonServers"]);
    assert_eq!(s.refusal("on"), "", "沒有停用的伺服器不得被拒絕");
    assert!(sb.spawn_log("on").exists() && !sb.spawn_log("off").exists());
}

/// 專案伺服器列在 `deniedMcpServers`。
#[test]
fn denied_server_shows_policy_message() {
    let sb = Sandbox::new();
    sb.write_project(json!({"good": sb.server("good"), "bad": sb.server("bad")}));
    sb.write_user_settings(json!({
        "enableAllProjectMcpServers": true,
        "deniedMcpServers": [{"serverName": "bad"}]
    }));
    let s = sb.run_print(&["good", "bad"], &[]);
    s.assert_ok();
    s.assert_refused("bad", &["is blocked by policy", "deniedMcpServers"]);
    assert_eq!(s.refusal("good"), "", "政策沒有列出的伺服器不得被拒絕");
    assert!(sb.spawn_log("good").exists() && !sb.spawn_log("bad").exists());
}

/// 完全沒設定：保留 `--mcp-config` 提示，不出現其他原因。
#[test]
fn unconfigured_server_keeps_mcp_config_hint() {
    let sb = Sandbox::new();
    sb.write_project(json!({"ok": sb.server("ok")}));
    sb.write_user_settings(json!({"enableAllProjectMcpServers": true}));
    let s = sb.run_print(&["never-heard-of"], &[]);
    s.assert_ok();
    s.assert_refused("never-heard-of", &["is not configured", "--mcp-config"]);
}

/// 使用者層與 local 層同名、命令不同。政策只擋 local 的命令時，不得改用使用者層的版本。
#[test]
fn denied_local_server_does_not_fall_back_to_the_user_one() {
    for denied in [false, true] {
        let sb = Sandbox::new();
        let mut local = sb.server("local");
        local["args"] = json!(["-I", FAKE, "normal"]); // 命令與使用者層不同
        let user = json!({"mcpServers": {"x": sb.server("user"), "ok": sb.server("ok")}});
        std::fs::write(sb.home.path().join(".claude.json"), user.to_string()).unwrap();
        let cwd = sb.cwd();
        let state = json!({"projects": {cwd.to_str().unwrap(): {"mcpServers": {"x": local}}}});
        std::fs::write(sb.home.path().join(".ommd.json"), state.to_string()).unwrap();
        let rules = if denied { json!([{"serverCommand": ["python3", "-I", FAKE, "normal"]}]) } else { json!([]) };
        sb.write_user_settings(json!({"deniedMcpServers": rules}));

        let s = sb.run_print(&["x"], &[]);
        s.assert_ok();
        assert!(sb.spawn_log("ok").exists(), "使用者層的其他伺服器照常啟動：{}", s.stderr());
        assert!(!sb.spawn_log("user").exists(), "denied={denied}：使用者層的同名伺服器不得啟動");
        assert_eq!(sb.spawn_log("local").exists(), !denied, "denied={denied}：{}", s.stderr());
        if denied {
            s.assert_refused("x", &["is blocked by policy"]);
        } else {
            assert_eq!(s.refusal("x"), "");
        }
    }
}
