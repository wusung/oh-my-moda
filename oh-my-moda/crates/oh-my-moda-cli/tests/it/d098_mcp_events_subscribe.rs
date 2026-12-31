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

struct Session {
    sb: Sandbox,
    stub: Arc<Stub>,
    term: Term,
}

fn subscribe() -> Value {
    json!({"server": "ev", "event": "build.finished", "arguments": {"branch_filter": "main"}, "description": "builds of main"})
}

fn call(name: &str, input: Value) -> Value {
    json!({"type": "tool_use", "id": "ev1", "name": name, "input": input})
}

/// 啟動互動會話並等 MCP 伺服器連上；`replies` 是模型依序的回覆。
fn start(args: &[&str], replies: Vec<Value>) -> Session {
    let sb = Sandbox::new();
    let (stub, port) = Stub::start(replies.into_iter().map(|block| Reply::Sse(vec![block])).collect());
    let config = sb.path("mcp.json");
    let server = json!({"command": "python3", "args": ["-I", SERVER, sb.path("tmp/ev.log")], "env": {}});
    std::fs::write(&config, json!({"mcpServers": {"ev": server}}).to_string()).unwrap();
    let mut cmd = sb.command(port, &[&["--interactive", "--mcp-config", config.to_str().unwrap()], args].concat());
    cmd.env("CLAUDE_CODE_EXPERIMENTAL_MCP_EVENTS", "1");
    let s = Session { sb, stub, term: Term::spawn(cmd, (100, 40)) };
    s.wait_server("tools/list");
    s
}

/// 完成暖身訊息並送出第二則訊息；模型在這一則以 `input` 呼叫 `McpEvents`。
/// 第 2 個請求是第二則訊息，第 3 個請求帶工具結果。
fn session(args: &[&str], input: Value) -> Session {
    let mut s = start(args, vec![text("WARM"), call("McpEvents", input), text("DONE")]);
    s.term.send("warm\r");
    s.term.wait_done(1);
    s.term.send("go\r");
    s
}

/// 核准訂閱，等這個回合結束而且伺服器已收到訂閱。
fn subscribed() -> Session {
    let mut s = session(&[], subscribe());
    s.approve();
    s
}

impl Session {
    /// 核准第 2 個回合的訂閱，等回合結束而且伺服器已收到。
    fn approve(&mut self) {
        self.wait_question();
        self.term.send("1");
        self.term.wait_done(2);
        self.wait_server("events/stream");
    }

    /// 送出斜線指令，等畫面出現它的結果。
    fn command(&mut self, command: &str, shown: &str) {
        self.term.send(&format!("{command}\r"));
        self.term.wait(shown, |s| idle(s) && s.all().iter().any(|l| l.contains(shown)));
    }

    /// 開 `/tasks` 選單，對唯一的一項（事件訂閱）按 `x`，等確認選單。
    fn stop_in_tasks(&mut self) {
        self.term.send("/tasks\r");
        self.term.wait("/tasks 選單", |s| s.all().iter().any(|l| l.contains("[訂閱中] builds of main")));
        self.term.send("x");
        self.term.wait("確認選單", |s| s.all().iter().any(|l| l.contains("停止事件訂閱？builds of main")));
    }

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
            assert!(Instant::now() < deadline, "伺服器沒有 {method}：{:?}\n{}", self.log(), self.term.screen().lines().join("\n"));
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
            let screen = s.lines().join("\n");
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
    let mut s = session(&[], subscribe());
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
    let s = session(&["--permission-mode", "bypassPermissions"], subscribe());
    assert!(s.outcome().contains("Claude cannot subscribe to MCP events in bypassPermissions mode"), "{}", s.outcome());
    assert!(!String::from_utf8_lossy(&s.term.raw()).contains(QUESTION), "不應詢問");
    s.assert_never_asked_server();
}

#[test]
fn d098_subscription_needs_a_description() {
    crate::isolated::isolated!();
    let s = session(&[], json!({"server": "ev", "event": "build.finished"}));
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

/// `/clear` 取消訂閱；伺服器之後仍送來的事件不交給模型。對照：`d098_events_wake_the_idle_session`。
#[test]
fn d098_clear_ends_the_subscription() {
    crate::isolated::isolated!();
    let mut s = subscribed();
    s.term.send("/clear\r");
    s.wait_server("notifications/cancelled");
    s.tell_server("push");
    s.wait_server("sent");
    s.term.wait("輸入列閒置", idle);
    s.term.send("again\r");
    let request = s.stub.request(4).to_string();
    assert!(request.contains("again") && !request.contains("EVENT-SENTINEL"), "{request}");
    assert!(!request.contains("Subscription stopped"), "{request}");
}

/// 停止本身不送請求：第 4 個請求就是下一則訊息，原因附在其中。
#[test]
fn d098_tasks_stops_a_subscription() {
    crate::isolated::isolated!();
    let mut s = subscribed();
    s.stop_in_tasks();
    s.term.send("\r");
    s.term.wait("停止結果", |s| idle(s) && s.all().iter().any(|l| l.contains("已停止事件訂閱：builds of main")));
    s.wait_server("notifications/cancelled");
    s.term.send("again\r");
    let request = s.stub.request(4).to_string();
    assert!(request.contains("again") && request.contains("[Subscription stopped: the user stopped it]"), "{request}");
}

#[test]
fn d098_tasks_cancel_keeps_the_subscription() {
    crate::isolated::isolated!();
    let mut s = subscribed();
    s.stop_in_tasks();
    s.term.send("\x1b[B");
    s.term.send("\r");
    s.term.wait("取消結果", |s| idle(s) && s.all().iter().any(|l| l.contains("已取消，未停止訂閱。")));
    s.tell_server("push");
    let request = s.stub.request(4).to_string();
    assert!(request.contains("EVENT-SENTINEL"), "{request}");
}

/// 以 bypass 啟動、切到 default 核准訂閱，再經計畫模式以選單的 `choice`（含 `label`）離開。
fn leave_plan_mode(choice: &str, label: &str) -> Session {
    let plan = call("ExitPlanMode", json!({"plan": "P"}));
    let replies = vec![text("WARM"), call("McpEvents", subscribe()), text("DONE"), plan, text("LEFT")];
    let mut s = start(&["--permission-mode", "bypassPermissions"], replies);
    s.command("/permission-mode default", "Permission mode set to");
    s.term.send("warm\r");
    s.term.wait_done(1);
    s.term.send("go\r");
    s.approve();
    s.command("/plan", "Enabled plan mode");
    s.term.send("leave\r");
    let option = format!("{choice}. {label}");
    s.term.wait(&option, |s| s.all().iter().any(|l| l.contains(&option)));
    s.term.send(choice); // 數字鍵直接選定
    s.term.wait_done(3);
    s
}

#[test]
fn d098_switching_to_bypass_stops_subscriptions() {
    crate::isolated::isolated!();
    let s = leave_plan_mode("3", "accept-bypass");
    let request = s.stub.request(5).to_string();
    let reason = "[Subscription stopped: the session has switched to a mode that bypasses permissions, and it was approved under one that asks.]";
    assert!(request.contains(reason), "{request}");
    s.wait_server("notifications/cancelled");
}

/// 對照：只有選項不同。
#[test]
fn d098_switching_to_manual_keeps_subscriptions() {
    crate::isolated::isolated!();
    let s = leave_plan_mode("2", "accept-manual");
    let request = s.stub.request(5).to_string();
    assert!(!request.contains("Subscription stopped"), "{request}");
    s.tell_server("push");
    let request = s.stub.request(6).to_string();
    assert!(request.contains("EVENT-SENTINEL"), "{request}");
}
