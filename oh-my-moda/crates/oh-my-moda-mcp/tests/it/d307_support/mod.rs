//! D-307 整合測試共用函式，供 d307_stdio_era.rs 與 d307_subscriptions.rs 使用。

use oh_my_moda_config::mcp::McpConfig;
use oh_my_moda_mcp::{McpClientPool, McpTimeouts};
use serde_json::{json, Value};
use std::path::Path;
use std::time::Duration;

const FAKE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/fake_discover_server.py");

fn config(
    name: &str,
    mode: &str,
    spawn_log: Option<&Path>,
    line_log: Option<&Path>,
    stderr_log: Option<&Path>,
    pid_log: Option<&Path>,
    count_log: Option<&Path>,
) -> McpConfig {
    let mut env = serde_json::Map::new();
    if let Some(p) = spawn_log {
        env.insert("FAKE_MCP_SPAWN_LOG".into(), json!(p.to_str().unwrap()));
    }
    if let Some(p) = line_log {
        env.insert("FAKE_MCP_LINE_LOG".into(), json!(p.to_str().unwrap()));
    }
    if let Some(p) = stderr_log {
        env.insert("FAKE_MCP_STDERR_LOG".into(), json!(p.to_str().unwrap()));
    }
    if let Some(p) = pid_log {
        env.insert("FAKE_MCP_PID_FILE".into(), json!(p.to_str().unwrap()));
    }
    if let Some(p) = count_log {
        env.insert("FAKE_MCP_SPAWN_COUNT_FILE".into(), json!(p.to_str().unwrap()));
    }
    let cfg = json!({"mcpServers": {name: {"command": "python3", "args": ["-I", FAKE, mode], "env": env}}});
    McpConfig::from_str(&cfg.to_string()).unwrap()
}

fn timeouts(startup_ms: u64) -> McpTimeouts {
    McpTimeouts { startup: Duration::from_millis(startup_ms), ..McpTimeouts::default() }
}

pub fn pool(
    name: &str,
    mode: &str,
    dir: &tempfile::TempDir,
    startup_ms: u64,
    stderr: bool,
    count: bool,
) -> McpClientPool {
    let spawn_log = dir.path().join("spawn.log");
    let line_log = dir.path().join("lines.log");
    let stderr_log = if stderr { Some(dir.path().join("stderr.log")) } else { None };
    let pid_log = Some(dir.path().join("pid.log"));
    let count_log = if count { Some(dir.path().join("count.log")) } else { None };
    let timeouts = timeouts(startup_ms);
    McpClientPool::new(config(name, mode, Some(&spawn_log), Some(&line_log), stderr_log.as_deref(), pid_log.as_deref(), count_log.as_deref()), timeouts)
}

pub fn pool_with_request_timeout(
    name: &str,
    mode: &str,
    dir: &tempfile::TempDir,
    startup_ms: u64,
    stderr: bool,
    count: bool,
    request_ms: u64,
) -> McpClientPool {
    let spawn_log = dir.path().join("spawn.log");
    let line_log = dir.path().join("lines.log");
    let stderr_log = if stderr { Some(dir.path().join("stderr.log")) } else { None };
    let pid_log = Some(dir.path().join("pid.log"));
    let count_log = if count { Some(dir.path().join("count.log")) } else { None };
    let timeouts = McpTimeouts {
        startup: Duration::from_millis(startup_ms),
        request: Duration::from_millis(request_ms), tool_call: Duration::from_millis(request_ms),
        ..McpTimeouts::default()
    };
    McpClientPool::new(config(name, mode, Some(&spawn_log), Some(&line_log), stderr_log.as_deref(), pid_log.as_deref(), count_log.as_deref()), timeouts)
}

/// 已解析的請求行（method 與是否帶新版三欄 `_meta`）。
#[derive(Clone, Debug)]
pub struct ReqLine {
    pub method: String,
    pub has_meta: bool,
    pub protocol_version: Option<String>,
}

/// 讀取假 server 收到的每一行 JSON，回傳請求（有 id）的 method、_meta 狀態與 protocolVersion。
pub fn request_lines(dir: &tempfile::TempDir) -> Vec<ReqLine> {
    let content = std::fs::read_to_string(dir.path().join("lines.log")).unwrap_or_default();
    let mut out = Vec::new();
    for line in content.lines() {
        let Ok(v): Result<Value, _> = serde_json::from_str(line) else { continue };
        let method = v.get("method").and_then(Value::as_str).unwrap_or("").to_string();
        if v.get("id").is_none() {
            continue; // 通知不算請求
        }
        let params = v.get("params").and_then(Value::as_object);
        let has_meta = params
            .and_then(|p| p.get("_meta").and_then(|m| m.as_object()))
            .map(|m| {
                m.contains_key("io.modelcontextprotocol/protocolVersion")
                    || m.contains_key("io.modelcontextprotocol/clientCapabilities")
                    || m.contains_key("io.modelcontextprotocol/clientInfo")
            })
            .unwrap_or(false);
        let protocol_version = params.and_then(|p| p.get("protocolVersion").and_then(Value::as_str)).map(|s| s.to_string());
        out.push(ReqLine { method, has_meta, protocol_version });
    }
    out
}

/// 讀取假 server 收到的所有原始方法（含通知），用於檢查 notifications/initialized。
pub fn all_methods(dir: &tempfile::TempDir) -> Vec<String> {
    let content = std::fs::read_to_string(dir.path().join("lines.log")).unwrap_or_default();
    let mut methods = Vec::new();
    for line in content.lines() {
        let Ok(v): Result<Value, _> = serde_json::from_str(line) else { continue };
        if let Some(m) = v.get("method").and_then(Value::as_str) {
            methods.push(m.to_string());
        }
    }
    methods
}

/// 讀取 stderr 內容。
pub fn stderr_text(dir: &tempfile::TempDir) -> String {
    std::fs::read_to_string(dir.path().join("stderr.log")).unwrap_or_default()
}

pub fn spawn_count(dir: &tempfile::TempDir) -> usize {
    std::fs::read_to_string(dir.path().join("spawn.log"))
        .unwrap_or_default()
        .lines()
        .count()
}

/// 讀取假 server 收到的所有行（含通知），用於比對訂閱請求的 params。
pub fn all_lines(dir: &tempfile::TempDir) -> Vec<String> {
    std::fs::read_to_string(dir.path().join("lines.log")).unwrap_or_default().lines().map(|s| s.to_string()).collect()
}
