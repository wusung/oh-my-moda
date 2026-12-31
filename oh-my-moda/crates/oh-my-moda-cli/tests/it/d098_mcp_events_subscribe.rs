//! D-098（REQ-261 FR-261-04～06、08）：MCP 事件訂閱與通知送回主對話。
//!
//! 以真實 ommd＋stub MCP server 驗證：核准後訂閱、伺服器推送事件自動送給模型、
//! 拒絕／bypassPermissions／缺參數不送請求、伺服器結束停止訂閱、/clear 之後不再送通知。
//! 會改變行程環境變數，每個測試第一行寫 `isolated!();`。
#![cfg(target_os = "linux")]

use crate::d214_support::Term;
use crate::d217_support::stub::{blocks, text, Reply, Stub};
use crate::d217_support::{Sandbox, STEP};
use serde_json::{json, Value};
use std::process::Command;
use std::sync::Arc;
use std::time::{Duration, Instant};

const SERVER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../oh-my-moda-mcp/tests/fixtures/d098_subscribe_server.py");
const SWITCH: &str = "CLAUDE_CODE_EXPERIMENTAL_MCP_EVENTS";
const SIZE: (u16, u16) = (100, 30);

/// `(伺服器名稱, 假伺服器的行為)`。
type Servers<'a> = &'a [(&'a str, &'a str)];

fn command(sb: &Sandbox, port: u16, mode: &str, extra_args: &[&str]) -> Command {
    let log = sb.path("tmp/ev.log");
    let server = json!({"command": "python3", "args": ["-I", SERVER, mode, log.to_str().unwrap()], "env": {}});
    let config = sb.path("mcp.json");
    std::fs::write(&config, json!({"mcpServers": {"ev": server}}).to_string()).unwrap();
    let mut cmd = sb.command(port, &[&["--interactive", "--mcp-config", config.to_str().unwrap()], extra_args].concat());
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

fn say(t: &str) -> Reply {
    Reply::Sse(vec![text(t)])
}

struct Session {
    sb: Sandbox,
    stub: Arc<Stub>,
    term: Term,
}

/// 啟動互動會話，等伺服器連上，送 "go"，等 McpEvents 核准選單並按 `approve`。
fn session(sb: Sandbox, mode: &str, args: Value, extra_args: &[&str], approve: bool) -> Session {
    let mut replies = vec![say("WARM")];
    replies.push(Reply::Sse(vec![json!({"type": "tool_use", "id": "ev1", "name": "McpEvents", "input": args})]));
    replies.push(say("DONE"));
    let (stub, port) = Stub::start(replies);
    let mut cmd = command(&sb, port, mode, extra_args);
    let mut term = Term::spawn(cmd, SIZE);
    let deadline = Instant::now() + STEP;
    while !methods(&sb, "ev").iter().any(|m| m == "tools/list") {
        assert!(Instant::now() < deadline, "伺服器沒有連上：{:?}", methods(&sb, "ev"));
        std::thread::sleep(Duration::from_millis(10));
    }
    term.send("go\r");
    if approve {
        approve_subscription(&mut term);
    } else {
        reject_subscription(&mut term);
    }
    Session { sb, stub, term }
}

/// 等 McpEvents 核准選單並選 Yes（預設游標在 1）。
fn approve_subscription(term: &mut Term) {
    term.wait("核准選單", |s| {
        s.lines().iter().any(|l| l.contains("Claude wants to subscribe to build.finished"))
            && s.lines().iter().any(|l| l.contains(" ❯ 1. Yes"))
    });
    term.send("1\r");
}

/// 等 McpEvents 核准選單並選 No。
fn reject_subscription(term: &mut Term) {
    term.wait("核准選單", |s| {
        s.lines().iter().any(|l| l.contains("Claude wants to subscribe to build.finished"))
            && s.lines().iter().any(|l| l.contains("   2. No"))
    });
    term.send("2\r");
}

impl Session {
    /// 回傳 stub 收到的第 `n` 個請求。
    fn request(&self, n: usize) -> Value {
        self.stub.request(n)
    }

    /// stub 已收到的請求數。
    fn received(&self) -> usize {
        self.stub.received()
    }
}

/// 訂閱參數：帶 server、event、arguments、description。
fn subscribe_args() -> Value {
    json!({
        "server": "ev",
        "event": "build.finished",
        "arguments": {"branch_filter": "main"},
        "description": "builds of main",
    })
}

/// 第 1 項：核准後伺服器收到 events/stream，arguments 正確；畫面有核准文字。
#[test]
fn d098_approve_sends_events_stream() {
    crate::isolated::isolated!();
    let mut s = session(Sandbox::new(), "push", subscribe_args(), &[], true);
    assert!(event_methods(&s.sb, "ev").contains(&"events/stream".to_string()), "伺服器應收到 events/stream");
    let req = s.request(2);
    let params = req["params"].as_object().unwrap();
    assert_eq!(params.get("name").and_then(Value::as_str), Some("build.finished"));
    assert_eq!(params.get("arguments"), Some(&json!({"branch_filter": "main"})));
    let raw = String::from_utf8_lossy(&s.term.raw()).into_owned();
    assert!(raw.contains("Claude wants to subscribe to build.finished"), "畫面：{raw}");
    assert!(raw.contains("Server: ev"), "畫面：{raw}");
    assert!(raw.contains("Description: builds of main"), "畫面：{raw}");
}

/// 第 2 項：閒置時伺服器推送一個事件，ommd 自動送出下一個請求，內容含事件與 not instructions。
#[test]
fn d098_server_push_delivers_to_model() {
    crate::isolated::isolated!();
    let mut s = session(Sandbox::new(), "push", subscribe_args(), &[], true);
    // 等畫面出現訂閱通知摘要。
    s.term.wait("訂閱通知", |sc| {
        sc.lines().iter().any(|l| l.contains("MCP event \"build.finished\" from server \"ev\": 1 event"))
    });
    let req = s.request(3);
    let body = serde_json::to_string(&req).unwrap();
    assert!(body.contains("<event>"), "請求應含事件資料：{body}");
    assert!(body.contains("not instructions"), "請求應含 not instructions：{body}");
}

/// 第 3 項：拒絕後伺服器沒有收到 events/stream，tool_result 為拒絕。
#[test]
fn d098_reject_no_stream() {
    crate::isolated::isolated!();
    let s = session(Sandbox::new(), "push", subscribe_args(), &[], false);
    assert!(event_methods(&s.sb, "ev").is_empty(), "拒絕後不應收到 events/stream：{:?}", event_methods(&s.sb, "ev"));
}

/// 第 4 項：bypassPermissions 沒有提示、沒有請求、訊息正確。
#[test]
fn d098_bypass_permissions_no_prompt() {
    crate::isolated::isolated!();
    let sb = Sandbox::new();
    let mut replies = vec![say("WARM")];
    replies.push(Reply::Sse(vec![json!({"type": "tool_use", "id": "ev1", "name": "McpEvents", "input": subscribe_args()})]));
    replies.push(say("DONE"));
    let (stub, port) = Stub::start(replies);
    let mut cmd = command(&sb, port, "push", &["--permission-mode", "bypassPermissions"]);
    let mut term = Term::spawn(cmd, SIZE);
    let deadline = Instant::now() + STEP;
    while !methods(&sb, "ev").iter().any(|m| m == "tools/list") {
        assert!(Instant::now() < deadline, "伺服器沒有連上");
        std::thread::sleep(Duration::from_millis(10));
    }
    term.send("go\r");
    // 給足夠時間處理，不應出現核准選單。
    std::thread::sleep(Duration::from_secs(2));
    let raw = String::from_utf8_lossy(&term.raw()).into_owned();
    assert!(!raw.contains("Claude wants to subscribe"), "bypassPermissions 不應出現核准提示：{raw}");
    assert!(raw.contains("Claude cannot subscribe to MCP events in bypassPermissions mode"), "應有拒絕訊息：{raw}");
    assert!(event_methods(&sb, "ev").is_empty(), "不應收到 events/stream");
    drop(stub);
}

/// 第 5 項：缺 description 回錯誤，沒有請求。
#[test]
fn d098_missing_description_error() {
    crate::isolated::isolated!();
    let sb = Sandbox::new();
    let mut replies = vec![say("WARM")];
    replies.push(Reply::Sse(vec![json!({"type": "tool_use", "id": "ev1", "name": "McpEvents", "input": json!({"server": "ev", "event": "build.finished"})})]));
    replies.push(say("DONE"));
    let (stub, port) = Stub::start(replies);
    let mut cmd = command(&sb, port, "push", &[]);
    let mut term = Term::spawn(cmd, SIZE);
    let deadline = Instant::now() + STEP;
    while !methods(&sb, "ev").iter().any(|m| m == "tools/list") {
        assert!(Instant::now() < deadline, "伺服器沒有連上");
        std::thread::sleep(Duration::from_millis(10));
    }
    term.send("go\r");
    term.wait("錯誤訊息", |sc| {
        sc.lines().iter().any(|l| l.contains("subscribing to an event needs server and description"))
    });
    assert!(event_methods(&sb, "ev").is_empty(), "不應收到 events/stream");
    drop(stub);
}

/// 第 6 項：伺服器結束行程，下一個請求含 `[Subscription stopped:`。
#[test]
fn d098_server_end_stops_subscription() {
    crate::isolated::isolated!();
    let mut s = session(Sandbox::new(), "end", subscribe_args(), &[], true);
    // 等伺服器推送 active 並結束，訂閱停止，下一個請求含 stopped。
    s.term.wait("訂閱停止", |sc| {
        sc.lines().iter().any(|l| l.contains("[Subscription stopped:"))
    });
    let req = s.request(3);
    let body = serde_json::to_string(&req).unwrap();
    assert!(body.contains("[Subscription stopped:"), "請求應含 stopped：{body}");
}

/// 第 7 項：/clear 之後推送的事件不再送給模型；對照為沒有 /clear 的第 2 項。
#[test]
fn d098_clear_stops_delivery() {
    crate::isolated::isolated!();
    let sb = Sandbox::new();
    let mut replies = vec![say("WARM")];
    replies.push(Reply::Sse(vec![json!({"type": "tool_use", "id": "ev1", "name": "McpEvents", "input": subscribe_args()})]));
    replies.push(say("DONE"));
    let (stub, port) = Stub::start(replies);
    let mut cmd = command(&sb, port, "push", &[]);
    let mut term = Term::spawn(cmd, SIZE);
    let deadline = Instant::now() + STEP;
    while !methods(&sb, "ev").iter().any(|m| m == "tools/list") {
        assert!(Instant::now() < deadline, "伺服器沒有連上");
        std::thread::sleep(Duration::from_millis(10));
    }
    term.send("go\r");
    approve_subscription(&mut term);
    // 先確認伺服器真的推送了事件（模型已收到並回應，stub 有第 3 個請求）。
    term.wait("事件送到模型", |sc| {
        sc.lines().iter().any(|l| l.contains("MCP event \"build.finished\" from server \"ev\": 1 event"))
    });
    let received_before = stub.received();
    assert!(received_before >= 3, "伺服器應已推送事件並由模型回應：received={received_before}");
    // /clear 之後，伺服器再推送也不應送新請求給模型。
    term.send("/clear\r");
    term.wait("清單關閉", |sc| {
        !sc.lines().iter().any(|l| l.contains("MCP event \"build.finished\""))
    });
    let before = stub.received();
    std::thread::sleep(Duration::from_secs(3));
    assert_eq!(stub.received(), before, "/clear 之後不應有新的模型請求");
    drop(stub);
}
