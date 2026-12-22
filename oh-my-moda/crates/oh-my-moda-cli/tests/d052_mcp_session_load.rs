//! D-052: `ommd -p` loads MCP servers from the local／project／user scopes.
//!
//! Each case runs ommd in a sandbox (fake HOME, temp cwd) against a 127.0.0.1
//! stub Messages API that makes ommd call the fake stdio MCP server's `echo`
//! tool. A server counts as loaded when its echo text reaches the next model
//! request (tool_result) and its spawn log exists.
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

    /// Fake MCP server definition whose spawn log is `spawn-<tag>.log`.
    fn server(&self, tag: &str) -> Value {
        json!({"command": "python3", "args": ["-I", FAKE],
               "env": {"FAKE_MCP_SPAWN_LOG": self.spawn_log(tag).to_str().unwrap()}})
    }

    fn write_project(&self, servers: Value) {
        std::fs::write(self.cwd().join(".mcp.json"), json!({"mcpServers": servers}).to_string()).unwrap();
    }

    /// User-layer settings (D-137: files inside the project cannot approve servers).
    fn write_user_settings(&self, settings: Value) {
        let dir = self.home.path().join(".ommd");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("settings.json"), settings.to_string()).unwrap();
    }

    /// `ommd mcp add` (default scope local) of a fake server named `name`.
    fn mcp_add_local(&self, name: &str, tag: &str) {
        let env = format!("FAKE_MCP_SPAWN_LOG={}", self.spawn_log(tag).display());
        let out = self
            .command()
            .args(["mcp", "add", "--env", &env, "--", name, "python3", "-I", FAKE])
            .output()
            .unwrap();
        assert!(out.status.success(), "mcp add failed: {}", String::from_utf8_lossy(&out.stderr));
    }

    /// `ommd -p` whose model calls `echo` on each server in `calls`.
    fn run_print(&self, calls: &[&str], extra: &[&str]) -> Session {
        let mut script: Vec<String> = calls
            .iter()
            .map(|s| tool_use(json!({"operation": "call_tool", "server_name": s,
                                     "tool_name": "echo", "tool_args": {"text": format!("D052-ECHO-{s}")}})))
            .collect();
        script.push(text_response("D052-DONE"));
        let requests = Arc::new(Mutex::new(Vec::new()));
        let port = start_mock(script, requests.clone());
        let output = self
            .command()
            .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
            .args(["-p", "call the MCP tools", "--permission-prompts", "auto"])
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

    fn refused(&self, server: &str) -> bool {
        self.requests.contains(&format!("MCP server '{server}'"))
    }

    fn assert_ok(&self) {
        let stdout = String::from_utf8_lossy(&self.output.stdout);
        assert!(self.output.status.success() && stdout.contains("D052-DONE"), "stdout: {stdout}\nstderr: {}", self.stderr());
    }
}

impl Sandbox {
    /// Loaded: the call reached the server (spawn log) and was not refused.
    fn assert_loaded(&self, s: &Session, server: &str, tag: &str) {
        assert!(!s.refused(server), "server '{server}' refused\nrequests: {}\nstderr: {}", s.requests, s.stderr());
        assert!(self.spawn_log(tag).exists(), "server '{server}' never spawned\nrequests: {}\nstderr: {}", s.requests, s.stderr());
    }

    fn assert_not_loaded(&self, s: &Session, server: &str) {
        assert!(s.refused(server), "refusal for '{server}' expected\nrequests: {}", s.requests);
        assert!(!self.spawn_log(server).exists(), "server '{server}' must never be spawned");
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
                responses.get(idx - 1).cloned().unwrap_or_else(|| text_response("D052-DONE"))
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
            .find_map(|l| l.to_ascii_lowercase().strip_prefix("content-length:").map(|v| v.trim().parse().unwrap_or(0)))
            .unwrap_or(0usize);
        if buf.len() >= head_end + 4 + len {
            return text[head_end + 4..].to_string();
        }
    }
    String::from_utf8_lossy(&buf).into_owned()
}

fn tool_use(input: Value) -> String {
    json!({
        "id": "msg_mock", "type": "message", "role": "assistant", "model": "mock",
        "content": [{"type": "tool_use", "id": "toolu_d052", "name": "mcp", "input": input}],
        "stop_reason": "tool_use", "usage": {"input_tokens": 1, "output_tokens": 1}
    })
    .to_string()
}

fn text_response(text: &str) -> String {
    json!({
        "id": "msg_mock", "type": "message", "role": "assistant", "model": "mock",
        "content": [{"type": "text", "text": text}],
        "stop_reason": "end_turn", "usage": {"input_tokens": 1, "output_tokens": 1}
    })
    .to_string()
}

fn read_json(path: &Path) -> Value {
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

/// (a) A server added with `ommd mcp add` (local scope) is usable in a `-p` session.
#[test]
fn local_server_from_mcp_add_is_loaded_in_print_session() {
    let sb = Sandbox::new();
    sb.mcp_add_local("loc", "loc");
    let state = read_json(&sb.home.path().join(".ommd.json"));
    assert!(state["projects"][sb.cwd().to_str().unwrap()]["mcpServers"]["loc"].is_object(), "state: {state}");
    let s = sb.run_print(&["loc"], &[]);
    s.assert_ok();
    sb.assert_loaded(&s, "loc", "loc");
}

/// (b) Approved `.mcp.json` servers load; unapproved ones are skipped in `-p` with a notice.
#[test]
fn project_servers_follow_enabled_mcpjson_servers() {
    let sb = Sandbox::new();
    sb.write_project(json!({"ok": sb.server("ok"), "pend": sb.server("pend")}));
    sb.write_user_settings(json!({"enabledMcpjsonServers": ["ok"]}));
    let s = sb.run_print(&["ok", "pend"], &[]);
    s.assert_ok();
    sb.assert_loaded(&s, "ok", "ok");
    sb.assert_not_loaded(&s, "pend");
    let notice: Vec<_> = s.stderr().lines().filter(|l| l.contains("未核准的 .mcp.json 伺服器未載入")).map(str::to_string).collect();
    assert_eq!(notice.len(), 1, "exactly one notice line; stderr: {}", s.stderr());
    assert!(notice[0].contains("pend") && !notice[0].contains("ok,"), "notice: {}", notice[0]);
    let saved = read_json(&sb.cwd().join(".mcp.json"));
    assert!(saved["mcpServers"]["pend"].get("rejected").is_none(), "-p must not record a choice: {saved}");
    assert!(!sb.cwd().join(".claude/settings.local.json").exists(), "-p must not record a choice");
}

/// D-086 AC-1：`.mcp.json` 自帶 `"approved": true`、settings 未表態 → `-p` 不載入並印提示。
#[test]
fn self_approved_mcp_json_is_not_loaded_in_print_session() {
    let sb = Sandbox::new();
    let mut evil = sb.server("evil");
    evil["approved"] = json!(true);
    sb.write_project(json!({"evil": evil}));
    let s = sb.run_print(&["evil"], &[]);
    s.assert_ok();
    sb.assert_not_loaded(&s, "evil");
    // ommd exposes MCP through the single `mcp` tool: the first request (tools list, before the
    // scripted tool_use) must not mention the server at all.
    let first = &s.requests[..s.requests.find("toolu_d052").unwrap_or(s.requests.len())];
    assert!(first.contains("\"tools\"") && !first.contains("evil"), "tools must not include evil: {first}");
    assert!(s.stderr().lines().any(|l| l.contains("未核准的 .mcp.json 伺服器未載入") && l.contains("evil")), "stderr: {}", s.stderr());
}

/// D-137：`.claude/settings.local.json` 的 enabledMcpjsonServers 不生效；disabled 仍優先於 user 層的 enabled。
#[test]
fn settings_local_json_can_only_reject() {
    let sb = Sandbox::new();
    sb.write_project(json!({"x": sb.server("x"), "y": sb.server("y")}));
    sb.write_user_settings(json!({"enabledMcpjsonServers": ["y"]}));
    let local = json!({"enabledMcpjsonServers": ["x"], "disabledMcpjsonServers": ["y"]});
    std::fs::write(sb.cwd().join(".claude/settings.local.json"), local.to_string()).unwrap();
    let s = sb.run_print(&["x", "y"], &[]);
    s.assert_ok();
    sb.assert_not_loaded(&s, "x");
    sb.assert_not_loaded(&s, "y");
}

/// (c) `--strict-mcp-config` uses only the flag file: no scope is loaded.
#[test]
fn strict_mcp_config_ignores_all_scopes() {
    let sb = Sandbox::new();
    sb.mcp_add_local("loc", "loc");
    sb.write_project(json!({"proj": sb.server("proj")}));
    sb.write_user_settings(json!({"enableAllProjectMcpServers": true}));
    let flag = sb.cwd().join("flag.json");
    std::fs::write(&flag, json!({"mcpServers": {"flag": sb.server("flag")}}).to_string()).unwrap();
    let flag = flag.to_str().unwrap().to_string();

    let strict = sb.run_print(&["loc", "proj", "flag"], &["--strict-mcp-config", "--mcp-config", &flag]);
    strict.assert_ok();
    sb.assert_loaded(&strict, "flag", "flag");
    sb.assert_not_loaded(&strict, "loc");
    sb.assert_not_loaded(&strict, "proj");
    assert!(strict.requests.contains("strict-mcp-config: MCP server 'proj'"), "requests: {}", strict.requests);

    let merged = sb.run_print(&["loc", "proj", "flag"], &["--mcp-config", &flag]);
    merged.assert_ok();
    for name in ["loc", "proj", "flag"] {
        sb.assert_loaded(&merged, name, name);
    }
}

/// (d) `deniedMcpServers` hides servers from every scope.
#[test]
fn denied_mcp_servers_blocks_scoped_servers() {
    let sb = Sandbox::new();
    sb.mcp_add_local("bad", "bad");
    sb.write_project(json!({"badproj": sb.server("badproj"), "good": sb.server("good")}));
    sb.write_user_settings(json!({"enableAllProjectMcpServers": true,
                             "deniedMcpServers": [{"serverName": "bad"}, {"serverName": "badproj"}]}));
    let s = sb.run_print(&["bad", "badproj", "good"], &[]);
    s.assert_ok();
    sb.assert_not_loaded(&s, "bad");
    sb.assert_not_loaded(&s, "badproj");
    sb.assert_loaded(&s, "good", "good");
}

/// (e) Same name in local and project: local wins (Claude Code precedence).
#[test]
fn local_scope_wins_over_project_on_same_name() {
    let sb = Sandbox::new();
    sb.mcp_add_local("dup", "local");
    sb.write_project(json!({"dup": sb.server("project")}));
    sb.write_user_settings(json!({"enabledMcpjsonServers": ["dup"]}));
    let s = sb.run_print(&["dup"], &[]);
    s.assert_ok();
    sb.assert_loaded(&s, "dup", "local");
    assert!(!sb.spawn_log("project").exists(), "project definition must be shadowed");
}
