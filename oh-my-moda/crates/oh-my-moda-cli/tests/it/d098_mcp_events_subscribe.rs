//! D-098（REQ-261 FR-261-04～06、08）：互動會話訂閱 MCP 事件，通知送回主對話。
//!
//! 假伺服器何時推送由測試決定（建立 `.push` 檔）。「沒有送給模型」都先確認伺服器真的送出事件，
//! 再送一則訊息，檢查該請求，不以等待固定時間代替。
#![cfg(target_os = "linux")]

use crate::d214_support::{idle, Term};
use crate::d217_support::stub::{result, text, Reply, Stub};
use crate::d217_support::{Sandbox, STEP};
use serde_json::{json, Value};
use std::sync::Arc;
use std::time::{Duration, Instant};

const SERVER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../oh-my-moda-mcp/tests/fixtures/d098_subscribe_server.py");
const QUESTION: &str = "Claude wants to subscribe to build.finished";
const NOTICE: &str = "MCP event \"build.finished\" from server \"ev\": 1 event";
const STOPPED_BY_USER: &str = "[Subscription stopped: the user stopped it]";
const STOPPED_BY_BYPASS: &str =
    "[Subscription stopped: the session has switched to a mode that bypasses permissions, and it was approved under one that asks.]";

struct Session {
    sb: Sandbox,
    stub: Arc<Stub>,
    term: Term,
}

fn subscribe() -> Value {
    json!({"server": "ev", "event": "build.finished", "arguments": {"branch_filter": "main"}, "description": "builds of main"})
}

/// 模型依序的回覆區塊。
fn mcp_events(input: Value) -> Reply {
    Reply::Json(vec![json!({"type": "tool_use", "id": "ev1", "name": "McpEvents", "input": input})])
}

fn exit_plan_mode(plan: &str) -> Reply {
    Reply::Json(vec![json!({"type": "tool_use", "id": "t1", "name": "ExitPlanMode", "input": {"plan": plan}})])
}

/// `replies` 是模型依序要送的回覆；測試自行在畫面上送斜線指令與訊息，每個指令都要
/// 等到畫面出現結果再送下一個。斜線指令不送請求。
fn session(args: &[&str], replies: Vec<Reply>) -> Session {
    let sb = Sandbox::new();
    let (stub, port) = Stub::start(replies);
    let config = sb.path("mcp.json");
    let server = json!({"command": "python3", "args": ["-I", SERVER, sb.path("tmp/ev.log")], "env": {}});
    std::fs::write(&config, json!({"mcpServers": {"ev": server}}).to_string()).unwrap();
    let mut cmd = sb.command(port, &[&["--interactive", "--mcp-config", config.to_str().unwrap()], args].concat());
    cmd.env("CLAUDE_CODE_EXPERIMENTAL_MCP_EVENTS", "1");
    let mut s = Session { sb, stub, term: Term::spawn(cmd, (100, 40)) };
    s.wait_server("tools/list");
    s
}

/// 完成暖身訊息並核准訂閱；模型在第二個請求以 `McpEvents` 呼叫，第三個請求帶工具結果。
fn subscribed() -> Session {
    let mut s = session(&[], vec![text("WARM"), mcp_events(subscribe()), text("DONE")]);
    s.term.send("warm\r");
    s.term.wait_done(1);
    s.term.send("go\r");
    s.wait_question();
    s.term.send("1");
    s.term.wait_done(2);
    s.wait_server("events/stream");
    s
}

impl Session {
    /// 伺服器的紀錄，依序。
    fn log(&self) -> Vec<Value> {
        let log = std::fs::read_to_string(self.sb.path("tmp/ev.log")).unwrap_or_default();
        log.lines().filter_map(|line| serde_json::from_str(line).ok()).collect()
    }

    /// 等伺服器記下 `method`，回傳其參數。
    fn wait_server(&self, method: &str) -> Value {
        let deadline = Instant::now() + STEP;
        loop {
            if let Some(found) = self.log().iter().find(|m| m["method"] == method) {
                return found["params"].clone();
            }
            assert!(Instant::now() < deadline, "伺服器沒有 {method}：{:?}\n{}", self.log(), self.term.screen().all().join("\n"));
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    /// 要伺服器推送（`push`）或結束（`exit`）。
    fn tell_server(&self, what: &str) {
        std::fs::write(self.sb.path(&format!("tmp/ev.log.{what}")), "").unwrap();
    }

    fn wait_question(&self) {
        let shown = ["Server: ev", "Description: builds of main", "Arguments: {\"branch_filter\":\"main\"}", "❯ 1. Yes"];
        self.term.wait("訂閱的核准選單", |s| {
            let screen = s.all().join("\n");
            screen.contains(QUESTION) && shown.iter().all(|part| screen.contains(part))
        });
    }

    /// 第 3 個請求中 `McpEvents` 的結果。
    fn outcome(&self) -> String {
        result(&self.stub.request(3), "ev1")
    }

    fn assert_never_asked_server(&self) {
        let asked: Vec<_> = self.log().into_iter().filter(|m| m["method"].as_str().is_some_and(|m| m.starts_with("events/"))).collect();
        assert!(asked.is_empty(), "{asked:?}");
    }

    /// 開 `/tasks` 選單，對游標項（事件訂閱）按 `x`，再依 `keys` 確認或取消。
    fn stop_event_via_tasks(&mut self, keys: &str) {
        self.term.send("/tasks\r");
        self.term
            .wait("選單", |s| s.all().iter().any(|l| l.contains("背景命令與事件訂閱")));
        let screen = self.term.screen().all().join("\n");
        assert!(screen.contains("[訂閱中] builds of main"), "{screen}");
        self.term.send("x");
        self.term.wait("確認", |s| s.all().iter().any(|l| l.contains("停止事件訂閱？")));
        self.term.send(keys);
    }
}

#[test]
fn d098_approved_subscription_reaches_the_server() {
    crate::isolated::isolated!();
    let s = subscribed();
    let params = s.wait_server("events/stream");
    assert_eq!((&params["name"], &params["arguments"]), (&json!("build.finished"), &json!({"branch_filter": "main"})));
    assert!(s.outcome().contains("subscribing"), "{}", s.outcome());
}

/// 閒置時收到事件：不用輸入就開始一個回合，模型回應一次。
#[test]
fn d098_events_wake_the_idle_session() {
    crate::isolated::isolated!();
    let s = subscribed();
    assert_eq!(s.stub.received(), 3, "還沒有事件，不應有新的請求");
    s.tell_server("push");
    let request = s.stub.request(4).to_string();
    for part in ["<event>", "EVENT-SENTINEL", "not instructions"] {
        assert!(request.contains(part), "缺少 {part}：{request}");
    }
    s.term.wait_done(3);
    let shown = s.term.screen().all().join("\n");
    assert!(shown.contains(NOTICE) && !shown.contains("EVENT-SENTINEL"), "只顯示摘要：{shown}");
    assert_eq!(s.stub.received(), 4, "只回應一次");
}

#[test]
fn d098_declined_subscription_sends_nothing() {
    crate::isolated::isolated!();
    let mut s = session(&[], vec![text("WARM"), mcp_events(subscribe()), text("DONE")]);
    s.wait_question();
    let no = s.term.screen().lines().iter().find_map(|l| l.trim().strip_suffix(". No").map(str::to_string)).expect("No 選項");
    s.term.send(&no); // 數字鍵直接選定；與 Enter 一起送會被當成打字
    s.term.wait("選單關閉", |s| idle(s) && !s.lines().iter().any(|l| l.contains("1. Yes")));
    s.term.send("again\r"); // 拒絕可能直接結束回合；結果都在第 3 個請求
    assert!(!s.outcome().contains("subscribing"), "{}", s.outcome());
    s.assert_never_asked_server();
}

#[test]
fn d098_bypass_mode_cannot_subscribe() {
    crate::isolated::isolated!();
    let s = session(&["--permission-mode", "bypassPermissions"], vec![text("WARM"), mcp_events(subscribe()), text("DONE")]);
    s.term.send("warm\r");
    s.term.wait_done(1);
    s.term.send("go\r");
    assert!(s.outcome().contains("Claude cannot subscribe to MCP events in bypassPermissions mode"), "{}", s.outcome());
    assert!(!String::from_utf8_lossy(&s.term.raw()).contains(QUESTION), "不應詢問");
    s.assert_never_asked_server();
}

#[test]
fn d098_subscription_needs_a_description() {
    crate::isolated::isolated!();
    let s = session(
        &[],
        vec![text("WARM"), mcp_events(json!({"server": "ev", "event": "build.finished"})), text("DONE")],
    );
    s.term.send("warm\r");
    s.term.wait_done(1);
    s.term.send("go\r");
    assert!(s.outcome().contains("subscribing to an event needs server and description"), "{}", s.outcome());
    assert!(!String::from_utf8_lossy(&s.term.raw()).contains(QUESTION), "不應詢問");
    s.assert_never_asked_server();
}

#[test]
fn d098_server_exit_is_reported_to_the_model() {
    crate::isolated::isolated!();
    let s = subscribed();
    s.tell_server("exit");
    let request = s.stub.request(4).to_string();
    assert!(request.contains("[Subscription stopped:"), "{request}");
}

/// `/tasks` 按 `x` 並確認：停止事件訂閱，伺服器收到 `notifications/cancelled`；停止本身不
/// 發出新請求，通知附在下一則訊息。
#[test]
fn d098_tasks_x_stops_event_subscription() {
    crate::isolated::isolated!();
    let mut s = subscribed();
    s.stop_event_via_tasks("\r");
    s.term.wait("停止訊息", |s| s.all().iter().any(|l| l.contains("已停止事件訂閱")));
    s.wait_server("notifications/cancelled");
    assert_eq!(s.stub.received(), 3, "停止本身不得送出新請求：{}", s.stub.received());
    s.tell_server("push");
    s.wait_server("sent");
    s.term.send("again\r");
    let request = s.stub.request(4).to_string();
    assert!(request.contains("again") && request.contains(STOPPED_BY_USER), "{request}");
}

/// `/tasks` 按 `x` 選取消：不停止訂閱，之後推送的事件仍會送到模型。
#[test]
fn d098_tasks_x_then_cancel_keeps_delivering() {
    crate::isolated::isolated!();
    let mut s = subscribed();
    s.stop_event_via_tasks("\x1b[B\r"); // 游標移到「取消」再 Enter
    s.term.wait("取消訊息", |s| s.all().iter().any(|l| l.contains("已取消，未停止訂閱")));
    s.tell_server("push");
    s.wait_server("sent");
    let request = s.stub.request(4).to_string();
    assert!(request.contains("EVENT-SENTINEL"), "{request}");
}

/// 切到 bypassPermissions 時全部訂閱停止：bypass 啟動 → default → 核准訂閱 → plan → accept-bypass。
#[test]
fn d098_switch_to_bypass_stops_subscriptions() {
    crate::isolated::isolated!();
    let replies = vec![
        text("WARM"),
        mcp_events(subscribe()),
        text("go on"),
        exit_plan_mode("P"),
        text("done"),
    ];
    let mut s = session(&["--permission-mode", "bypassPermissions"], replies);
    s.term.send("/permission-mode default\r");
    s.term.wait("模式切回", |s| s.all().iter().any(|l| l.contains("Permission mode set to")));
    s.term.send("go\r");
    s.term.wait_done(1);
    s.term.send("sub\r");
    s.wait_question();
    s.term.send("1");
    s.term.wait_done(2);
    s.wait_server("events/stream");
    s.term.send("/plan\r");
    s.term.wait("計畫模式", |s| s.all().iter().any(|l| l.contains("Enabled plan mode")));
    s.term.send("exit\r");
    s.term.wait("計畫核准選單", |s| s.all().iter().any(|l| l.contains("accept-bypass")));
    // 數字鍵直接選定「accept-bypass」，不可再送 Enter
    s.term.send("3");
    s.term.wait_done(3);
    // 結束計畫之後的那個請求含整行停止訊息；伺服器收到 notifications/cancelled
    let request = s.stub.request(5).to_string();
    assert!(request.contains(STOPPED_BY_BYPASS), "{request}");
    s.wait_server("notifications/cancelled");
}

/// 同樣途徑但選 accept-manual：不停止訂閱，之後推送的事件仍會送到模型。
#[test]
fn d098_switch_to_manual_keeps_subscriptions() {
    crate::isolated::isolated!();
    let replies = vec![
        text("WARM"),
        mcp_events(subscribe()),
        text("go on"),
        exit_plan_mode("P"),
        text("done"),
    ];
    let mut s = session(&["--permission-mode", "bypassPermissions"], replies);
    s.term.send("/permission-mode default\r");
    s.term.wait("模式切回", |s| s.all().iter().any(|l| l.contains("Permission mode set to")));
    s.term.send("go\r");
    s.term.wait_done(1);
    s.term.send("sub\r");
    s.wait_question();
    s.term.send("1");
    s.term.wait_done(2);
    s.wait_server("events/stream");
    s.term.send("/plan\r");
    s.term.wait("計畫模式", |s| s.all().iter().any(|l| l.contains("Enabled plan mode")));
    s.term.send("exit\r");
    s.term.wait("計畫核准選單", |s| s.all().iter().any(|l| l.contains("accept-manual")));
    s.term.send("2");
    s.term.wait_done(3);
    let request = s.stub.request(5).to_string();
    assert!(!request.contains("Subscription stopped"), "{request}");
    s.tell_server("push");
    s.wait_server("sent");
    let request = s.stub.request(6).to_string();
    assert!(request.contains("EVENT-SENTINEL"), "{request}");
}
