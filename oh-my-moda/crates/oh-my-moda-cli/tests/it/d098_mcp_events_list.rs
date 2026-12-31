//! D-098（REQ-261 FR-261-02、04、08）：互動會話以 `McpEvents` 列出 MCP 伺服器提供的事件。
//!
//! 互動模式不等 MCP 連線，所以先送一則暖身訊息，從第二則訊息的請求開始檢查。
//! 「沒有工具」的情境都檢查伺服器自己的工具仍在，並以 `d098_lists_events` 為對照。
#![cfg(target_os = "linux")]

use crate::d214_support::Term;
use crate::d217_support::stub::{blocks, text, Reply, Stub};
use crate::d217_support::{Sandbox, STEP};
use serde_json::{json, Value};
use std::process::Command;
use std::sync::Arc;
use std::time::{Duration, Instant};

const SERVER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../oh-my-moda-mcp/tests/fixtures/d098_events_server.py");
const SWITCH: &str = "CLAUDE_CODE_EXPERIMENTAL_MCP_EVENTS";
const SIZE: (u16, u16) = (100, 30);

/// `(伺服器名稱, 假伺服器的行為)`。
type Servers<'a> = &'a [(&'a str, &'a str)];

fn command(sb: &Sandbox, port: u16, servers: Servers, args: &[&str]) -> Command {
    let entry = |name: &str, mode: &str| {
        let log = sb.path(&format!("tmp/{name}.log"));
        json!({"command": "python3", "args": ["-I", SERVER, mode, log.to_str().unwrap()], "env": {}})
    };
    let servers: serde_json::Map<_, _> = servers.iter().map(|(name, mode)| (name.to_string(), entry(name, mode))).collect();
    let config = sb.path("mcp.json");
    std::fs::write(&config, json!({"mcpServers": servers}).to_string()).unwrap();
    let mut cmd = sb.command(port, &[args, &["--mcp-config", config.to_str().unwrap()]].concat());
    cmd.env(SWITCH, "1");
    cmd
}

/// 伺服器收到的方法，依序。
fn methods(sb: &Sandbox, server: &str) -> Vec<String> {
    let log = std::fs::read_to_string(sb.path(&format!("tmp/{server}.log"))).unwrap_or_default();
    let method = |line: &str| Some(serde_json::from_str::<Value>(line).ok()?["method"].as_str()?.to_string());
    log.lines().filter_map(method).collect()
}

fn event_methods(sb: &Sandbox, server: &str) -> Vec<String> {
    methods(sb, server).into_iter().filter(|m| m.starts_with("events/")).collect()
}

fn tools(request: &Value) -> Vec<String> {
    request["tools"].as_array().unwrap().iter().map(|t| t["name"].as_str().unwrap().to_string()).collect()
}

fn has(tools: &[String], name: &str) -> bool {
    tools.iter().any(|t| t == name)
}

fn say(t: &str) -> Reply {
    Reply::Sse(vec![text(t)])
}

struct Session {
    sb: Sandbox,
    stub: Arc<Stub>,
    term: Term,
}

/// 啟動互動會話，等所有伺服器連上並完成暖身訊息。`call` 是第二則訊息時模型對 `McpEvents` 的呼叫。
fn session(sb: Sandbox, servers: Servers, switch: bool, call: Option<Value>) -> Session {
    let mut replies = vec![say("WARM")];
    replies.extend(call.map(|input| Reply::Sse(vec![json!({"type": "tool_use", "id": "ev1", "name": "McpEvents", "input": input})])));
    replies.push(say("DONE"));
    let (stub, port) = Stub::start(replies);
    let mut cmd = command(&sb, port, servers, &["--interactive"]);
    if !switch {
        cmd.env_remove(SWITCH);
    }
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
    /// 送第二則訊息，回傳該訊息的第一個請求。
    fn go(&mut self) -> Value {
        self.term.send("go\r");
        self.term.wait_done(2);
        self.stub.request(2)
    }

    /// 送第二則訊息，回傳 `McpEvents` 的結果文字與是否為錯誤。
    fn result(&mut self) -> (String, bool) {
        self.go();
        let found: Vec<_> = blocks(&self.stub.request(3)).into_iter().filter(|(_, b)| b["tool_use_id"] == "ev1").collect();
        assert_eq!(found.len(), 1, "{found:?}");
        let block = &found[0].1;
        let output = match &block["content"] {
            Value::String(s) => s.clone(),
            parts => parts[0]["text"].as_str().unwrap_or_else(|| panic!("{block}")).to_string(),
        };
        (output, block["is_error"] == true)
    }
}

/// 列出的事件沒有只支援 webhook 的，也沒有 `delivery`、`_meta`；模型呼叫之前不查詢伺服器。
#[test]
fn d098_lists_events() {
    crate::isolated::isolated!();
    let mut s = session(Sandbox::new(), &[("ev", "webhook")], true, Some(json!({})));
    assert!(event_methods(&s.sb, "ev").is_empty(), "模型呼叫之前不查詢事件");
    let (output, error) = s.result();
    let offered = tools(&s.stub.request(2));
    assert!(has(&offered, "McpEvents") && has(&offered, "mcp__ev__echo"), "{offered:?}");
    assert!(!error, "{output}");
    let output: Value = serde_json::from_str(&output).unwrap();
    let expected = json!({"events": [{
        "server": "ev",
        "name": "build.finished",
        "title": "Build finished",
        "description": "A build has completed",
        "inputSchema": {"type": "object", "properties": {"branch_filter": {"type": "string"}}},
        "payloadSchema": {"type": "object", "properties": {"exit_status": {"type": "integer"}}},
    }]});
    assert_eq!(output, expected);
    assert_eq!(event_methods(&s.sb, "ev"), ["events/list"]);
}

/// 沒有開關、伺服器沒有宣告、舊版伺服器、被 deny：都沒有這個工具，伺服器的工具仍在。
#[test]
fn d098_tool_is_absent_without_its_conditions() {
    crate::isolated::isolated!();
    for (case, mode, switch, deny) in [
        ("沒有開關", "webhook", false, false),
        ("沒有宣告", "no_ext", true, false),
        ("舊版", "old", true, false),
        ("deny", "webhook", true, true),
    ] {
        let sb = Sandbox::new();
        if deny {
            sb.settings(json!({"permissions": {"deny": ["McpEvents"]}}));
        }
        let mut s = session(sb, &[("ev", mode)], switch, None);
        let offered = tools(&s.go());
        assert!(!has(&offered, "McpEvents"), "{case}：{offered:?}");
        assert!(has(&offered, "mcp__ev__echo"), "{case}：{offered:?}");
        assert!(event_methods(&s.sb, "ev").is_empty(), "{case}");
    }
}

#[test]
fn d098_tool_is_absent_in_print_mode() {
    crate::isolated::isolated!();
    let sb = Sandbox::new();
    let (stub, port) = Stub::start(vec![Reply::Json(vec![text("DONE")])]);
    let out = command(&sb, port, &[("ev", "webhook")], &["-p", "go"]).stdin(std::process::Stdio::null()).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let offered = tools(&stub.request(1));
    assert!(!has(&offered, "McpEvents"), "{offered:?}");
    assert!(has(&offered, "mcp__ev__echo"), "{offered:?}");
}

/// 未設定的伺服器、沒有提供事件的伺服器、想要訂閱：都是錯誤，不查詢任何伺服器。
#[test]
fn d098_bad_calls_are_errors() {
    crate::isolated::isolated!();
    for (input, expected) in [
        (json!({"server": "nope"}), "MCP server 'nope' is not configured"),
        (json!({"server": "plain"}), "MCP server 'plain' does not offer events"),
        (json!({"server": "ev", "event": "build.finished"}), "subscribing to an event needs server and description"),
    ] {
        let mut s = session(Sandbox::new(), &[("ev", "webhook"), ("plain", "no_ext")], true, Some(input.clone()));
        let (output, error) = s.result();
        assert!(error, "{input}：{output}");
        assert!(output.contains(expected), "{input}：{output}");
        for server in ["ev", "plain"] {
            assert!(event_methods(&s.sb, server).is_empty(), "{input}：{server}");
        }
    }
}

/// 一台失敗不影響另一台；沒有提供事件的伺服器不查詢，也不算失敗。
#[test]
fn d098_one_failing_server_does_not_hide_the_others() {
    crate::isolated::isolated!();
    let servers = [("bad", "events_error"), ("ev", "webhook"), ("plain", "no_ext")];
    let mut s = session(Sandbox::new(), &servers, true, Some(json!({})));
    let (output, error) = s.result();
    assert!(!error, "{output}");
    let output: Value = serde_json::from_str(&output).unwrap();
    let events = output["events"].as_array().unwrap();
    assert_eq!(events.len(), 1, "{output}");
    assert_eq!((&events[0]["server"], &events[0]["name"]), (&json!("ev"), &json!("build.finished")));
    let unavailable = output["unavailable"].as_array().unwrap();
    assert_eq!(unavailable.len(), 1, "{output}");
    assert_eq!(unavailable[0]["server"], "bad");
    assert!(unavailable[0]["reason"].as_str().unwrap().contains("Method not found"), "{output}");
    assert!(event_methods(&s.sb, "plain").is_empty());
}
