//! D-097：MCP 事件開關改用環境變數（REQ-261 AC-261-01）。
//!
//! 以真實 ommd＋stub MCP server 驗證開關：開啟時 `McpEvents` 出現在工具清單中，
//! 關閉時不出現。伺服器推送的事件不再自動顯示（該行為已移除，由 McpEvents 訂閱取代）。
//! 會改變行程環境變數，每個測試第一行寫 `isolated!();`。
#![cfg(target_os = "linux")]

use crate::d214_support::Term;
use crate::d217_support::stub::{blocks, text, Reply, Stub};
use crate::d217_support::{Sandbox, STEP};
use serde_json::{json, Value};
use std::process::Command;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

const SERVER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../oh-my-moda-mcp/tests/fixtures/d098_events_server.py");
const SWITCH: &str = "CLAUDE_CODE_EXPERIMENTAL_MCP_EVENTS";
/// 舊鍵棄用警告的特徵字串（與 crates/oh-my-moda-config/src/mcp_events.rs 的 eprintln 一致）。
const DEPRECATED: &str = "key \"mcpEventSubscriptions\" is deprecated";
const SIZE: (u16, u16) = (100, 30);

/// `(伺服器名稱, 假伺服器的行為)`。
type Servers<'a> = &'a [(&'a str, &'a str)];

fn command(sb: &Sandbox, port: u16, servers: Servers, switch: bool, extra_args: &[&str]) -> Command {
    let entry = |name: &str, mode: &str| {
        let log = sb.path(&format!("tmp/{name}.log"));
        json!({"command": "python3", "args": ["-I", SERVER, mode, log.to_str().unwrap()], "env": {}})
    };
    let servers: serde_json::Map<_, _> = servers.iter().map(|(name, mode)| (name.to_string(), entry(name, mode))).collect();
    let config = sb.path("mcp.json");
    std::fs::write(&config, json!({"mcpServers": servers}).to_string()).unwrap();
    let mut cmd = sb.command(port, &[&["--interactive", "--mcp-config", config.to_str().unwrap()], extra_args].concat());
    if switch {
        cmd.env(SWITCH, "1");
    }
    cmd
}

/// 工具清單中的工具名稱。
fn tools(request: &Value) -> Vec<String> {
    request["tools"].as_array().unwrap().iter().map(|t| t["name"].as_str().unwrap().to_string()).collect()
}

fn has(tools: &[String], name: &str) -> bool {
    tools.iter().any(|t| t == name)
}

fn say(t: &str) -> Reply {
    Reply::Sse(vec![text(t)])
}

struct Session<'a> {
    sb: &'a Sandbox,
    stub: Arc<Stub>,
    term: Term,
}

/// 啟動互動會話，等伺服器連上，送暖身訊息，送第二則訊息（模型呼叫 McpEvents 列出）。
fn session<'a>(sb: &'a Sandbox, servers: Servers, switch: bool, extra_args: &[&str]) -> Session<'a> {
    let mut replies = vec![say("WARM")];
    replies.push(Reply::Sse(vec![json!({"type": "tool_use", "id": "ev1", "name": "McpEvents", "input": json!({})})]));
    replies.push(say("DONE"));
    let (stub, port) = Stub::start(replies);
    let mut cmd = command(&sb, port, servers, switch, extra_args);
    let mut term = Term::spawn(cmd, SIZE);
    let deadline = Instant::now() + STEP;
    for (name, _) in servers {
        while !methods(&sb, name).iter().any(|m| m == "tools/list") {
            assert!(Instant::now() < deadline, "{name} 沒有連上：{:?}", methods(&sb, name));
            std::thread::sleep(Duration::from_millis(10));
        }
    }
    term.send("warm\r");
    term.wait_done(1);
    Session { sb, stub, term }
}

impl Session {
    /// 回傳 stub 收到的第 `n` 個請求。
    fn request(&self, n: usize) -> Value {
        self.stub.request(n)
    }
}

/// 伺服器收到的方法，依序。
fn methods(sb: &Sandbox, server: &str) -> Vec<String> {
    let log = std::fs::read_to_string(sb.path(&format!("tmp/{server}.log"))).unwrap_or_default();
    let method = |line: &str| Some(serde_json::from_str::<Value>(line).ok()?["method"].as_str()?.to_string());
    log.lines().filter_map(method).collect()
}

/// 開啟開關：第二則請求的 tools 含 McpEvents；關閉：不含。五個情境都斷言 mcp__ev__echo 存在。
fn check_tools(sb: &Sandbox, servers: Servers, switch: bool, expect_mcp_events: bool, extra_args: &[&str]) {
    let mut s = session(sb, servers, switch, extra_args);
    let offered = tools(&s.request(2));
    assert_eq!(has(&offered, "McpEvents"), expect_mcp_events, "switch={switch}：{offered:?}");
    assert!(has(&offered, "mcp__ev__echo"), "伺服器工具應仍在：{offered:?}");
}

/// 斷言：沒有棄用警告。
fn no_deprecation_warning(term: &Term) {
    let raw = String::from_utf8_lossy(&term.raw()).into_owned();
    assert!(!raw.contains(DEPRECATED), "不應有棄用警告：\n{raw}");
}

/// 斷言：恰一則棄用警告。
fn one_deprecation_warning(term: &Term) {
    let raw = String::from_utf8_lossy(&term.raw()).into_owned();
    assert_eq!(raw.matches(DEPRECATED).count(), 1, "應恰有一則棄用警告：\n{raw}");
}

#[test]
fn t1_no_env_no_settings_no_subscription() {
    crate::isolated::isolated!();
    let sb = Sandbox::new();
    check_tools(&sb, &[("ev", "webhook")], false, false, &[]);
}

#[test]
fn t2_env_var_1_subscribed() {
    crate::isolated::isolated!();
    let sb = Sandbox::new();
    check_tools(&sb, &[("ev", "webhook")], true, true, &[]);
}

#[test]
fn t3_user_settings_env_1_subscribed() {
    crate::isolated::isolated!();
    let sb = Sandbox::new();
    sb.settings(json!({"env": {"CLAUDE_CODE_EXPERIMENTAL_MCP_EVENTS": "1"}}));
    check_tools(&sb, &[("ev", "webhook")], false, true, &[]);
}

#[test]
fn t4_project_local_settings_env_1_no_subscription() {
    crate::isolated::isolated!();
    let sb = Sandbox::new();
    std::fs::create_dir_all(sb.path("proj/.claude")).unwrap();
    std::fs::write(
        sb.path("proj/.claude/settings.json"),
        json!({"env": {"CLAUDE_CODE_EXPERIMENTAL_MCP_EVENTS": "1"}}).to_string(),
    )
    .unwrap();
    std::fs::write(
        sb.path("proj/.claude/settings.local.json"),
        json!({"env": {"CLAUDE_CODE_EXPERIMENTAL_MCP_EVENTS": "1"}}).to_string(),
    )
    .unwrap();
    check_tools(&sb, &[("ev", "webhook")], false, false, &[]);
}

#[test]
fn t5_legacy_key_true_subscribed_with_one_warning() {
    crate::isolated::isolated!();
    let sb = Sandbox::new();
    sb.settings(json!({"mcpEventSubscriptions": true}));
    let mut s = session(&sb, &[("ev", "webhook")], false, &[]);
    let offered = tools(&s.request(2));
    assert!(has(&offered, "McpEvents"), "{offered:?}");
    assert!(has(&offered, "mcp__ev__echo"), "{offered:?}");
    // 暖身訊息已送完，等畫面穩定後檢查棄用警告。
    thread::sleep(Duration::from_secs(1));
    one_deprecation_warning(&s.term);
}
