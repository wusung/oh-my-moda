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
            .map(|s| {
                resource_tool(s, json!({"server": s, "uri": "mem://x"}))
            })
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
        Session {
            output,
            requests,
        }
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

    /// 該伺服器的 tool_result 是否含預期的 D-080 錯誤文字片段。
    fn refused_msg(&self, server: &str, needle: &str) -> bool {
        self.requests.contains(&format!("MCP server '{server}' {needle}"))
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

fn resource_tool(server: &str, input: Value) -> String {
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

/// (a) `.mcp.json` 伺服器未核准：`-p` 不載入，呼叫 ReadMcpResourceTool 回「未核准」訊息。
#[test]
fn unapproved_server_shows_approval_message() {
    let sb = Sandbox::new();
    sb.write_project(json!({"ok": sb.server("ok"), "pend": sb.server("pend")}));
    sb.write_user_settings(json!({"enabledMcpjsonServers": ["ok"]}));
    let s = sb.run_print(&["ok", "pend"], &[]);
    s.assert_ok();
    // ok 是正常伺服器（ReadMcpResourceTool 會連線失敗，但 check_server 先通過）；pend 未核准。
    assert!(
        s.refused_msg("pend", "is not approved"),
        "pend 應給出未核准訊息：{}",
        s.requests
    );
    assert!(
        s.refused_msg("pend", "/mcp"),
        "未核准訊息應提到 /mcp：{}",
        s.requests
    );
    assert!(
        s.refused_msg("pend", "enabledMcpjsonServers"),
        "未核准訊息應提到 enabledMcpjsonServers：{}",
        s.requests
    );
}

/// (b) 列在 `disabledMcpjsonServers`：呼叫 ReadMcpResourceTool 回「被停用」訊息。
#[test]
fn disabled_server_shows_disabled_message() {
    let sb = Sandbox::new();
    sb.write_project(json!({"on": sb.server("on"), "off": sb.server("off")}));
    sb.write_user_settings(json!({
        "enableAllProjectMcpServers": true,
        "disabledMcpjsonServers": ["off"]
    }));
    let s = sb.run_print(&["on", "off"], &[]);
    s.assert_ok();
    assert!(
        s.refused_msg("off", "is disabled"),
        "off 應給出被停用訊息：{}",
        s.requests
    );
    assert!(
        s.refused_msg("off", "disabledMcpjsonServers"),
        "被停用訊息應提到 disabledMcpjsonServers：{}",
        s.requests
    );
}

/// (c) 列在 `deniedMcpServers`（serverName）：呼叫 ReadMcpResourceTool 回「被政策拒絕」訊息。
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
    assert!(
        s.refused_msg("bad", "is blocked by policy"),
        "bad 應給出政策拒絕訊息：{}",
        s.requests
    );
    assert!(
        s.refused_msg("bad", "deniedMcpServers"),
        "政策拒絕訊息應提到 deniedMcpServers：{}",
        s.requests
    );
}

/// (d) 完全沒設定的伺服器：保留既有「pass --mcp-config」提示，不泄漏其他原因。
#[test]
fn unconfigured_server_keeps_mcp_config_hint() {
    let sb = Sandbox::new();
    sb.write_project(json!({"ok": sb.server("ok")}));
    sb.write_user_settings(json!({"enableAllProjectMcpServers": true}));
    let s = sb.run_print(&["ok", "never-heard-of"], &[]);
    s.assert_ok();
    assert!(
        s.refused_msg("never-heard-of", "is not configured"),
        "未設定伺服器應給出 --mcp-config 提示：{}",
        s.requests
    );
    assert!(
        s.refused_msg("never-heard-of", "--mcp-config"),
        "未設定訊息應提到 --mcp-config：{}",
        s.requests
    );
    assert!(
        !s.requests.contains("blocked by policy")
            && !s.requests.contains("is disabled")
            && !s.requests.contains("is not approved"),
        "未設定伺服器不得洩漏被擋原因：{}",
        s.requests
    );
}

/// (e) `deniedMcpServers` 的 `serverCommand` 規則只擋 local 那個同名伺服器：
/// 使用者層與 local 層同名但不同 command，政策以 serverCommand 匹配 local 定義，
/// 兩個都不啟動；沒有政策時 local 那個會啟動。
#[test]
fn server_command_policy_only_blocks_matching_local_server() {
    let sb = Sandbox::new();
    // local 層：X 用命令 A（log-a）；使用者層：X 用命令 B（log-b）。
    let local_x = json!({
        "command": "python3",
        "args": ["-I", FAKE, sb.spawn_log("xa").to_str().unwrap(), "xa"]
    });
    let user_x = json!({
        "command": "python3",
        "args": ["-I", FAKE, sb.spawn_log("xb").to_str().unwrap(), "xb"]
    });
    sb.write_project(json!({"X": local_x}));
    sb.write_user_settings(json!({
        "deniedMcpServers": [{"serverCommand": ["python3", "-I", FAKE, sb.spawn_log("xa").to_str().unwrap(), "xa"]}]
    }));
    let s = sb.run_print(&["X"], &[]);
    s.assert_ok();
    // 被 serverCommand 政策擋下：X 不啟動（兩個 spawn log 都不存在）。
    assert!(!sb.spawn_log("xa").exists(), "local 定義被政策擋下不得啟動");
    assert!(!sb.spawn_log("xb").exists(), "使用者層同名伺服器被遮蔽，也不啟動");
    assert!(
        s.refused_msg("X", "is blocked by policy"),
        "X 應給出政策拒絕訊息：{}",
        s.requests
    );
}

/// (e) 對照：沒有 `deniedMcpServers` 時，local 層的同名伺服器會啟動。
#[test]
fn without_policy_local_server_starts() {
    let sb = Sandbox::new();
    let local_x = json!({
        "command": "python3",
        "args": ["-I", FAKE, sb.spawn_log("xa").to_str().unwrap(), "xa"]
    });
    sb.write_project(json!({"X": local_x}));
    sb.write_user_settings(json!({}));
    let s = sb.run_print(&["X"], &[]);
    s.assert_ok();
    assert!(sb.spawn_log("xa").exists(), "無政策時 local 定義應啟動");
}
