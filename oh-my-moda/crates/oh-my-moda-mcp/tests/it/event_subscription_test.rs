//! SA-267 (REQ-261): opt-in MCP server event subscription.
//!
//! Fake server mode "events" (tests/fixtures/fake_mcp_server.py) declares
//! `resources.subscribe`, pushes `notifications/message` and
//! `notifications/resources/updated` right after `notifications/initialized`,
//! and logs every `resources/subscribe` it receives.

use oh_my_moda_config::mcp::McpConfig;
use oh_my_moda_mcp::{McpClientPool, McpEvent, McpEventKind, McpEventSink, McpTimeouts};
use serde_json::json;
use std::sync::{Arc, Mutex};
use std::time::Duration;

const FAKE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/fake_mcp_server.py");

fn config(mode: &str, sub_log: &std::path::Path) -> McpConfig {
    let cfg = json!({"mcpServers": {
        "ev": {"command": "python3", "args": ["-I", FAKE, mode],
               "env": {"FAKE_MCP_SUBSCRIBE_LOG": sub_log.to_str().unwrap()}}
    }});
    McpConfig::from_str(&cfg.to_string()).unwrap()
}

fn timeouts() -> McpTimeouts {
    McpTimeouts { startup: Duration::from_secs(10), request: Duration::from_secs(10), tool_call: Duration::from_secs(10), ..McpTimeouts::default() }
}

fn collector() -> (McpEventSink, Arc<Mutex<Vec<McpEvent>>>) {
    let seen: Arc<Mutex<Vec<McpEvent>>> = Arc::default();
    let sink_seen = seen.clone();
    let sink: McpEventSink = Arc::new(move |ev: McpEvent| sink_seen.lock().unwrap().push(ev));
    (sink, seen)
}

async fn wait_for(seen: &Arc<Mutex<Vec<McpEvent>>>, n: usize) -> Vec<McpEvent> {
    for _ in 0..100 {
        if seen.lock().unwrap().len() >= n {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    seen.lock().unwrap().clone()
}

fn read_log(p: &std::path::Path) -> String {
    std::fs::read_to_string(p).unwrap_or_default()
}

#[tokio::test]
async fn events_off_tool_calls_unchanged_and_no_subscribe() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("sub.log");
    let pool = McpClientPool::new(config("events", &log), timeouts());
    let client = pool.client("ev").await.unwrap();
    let res = client.call_tool("echo", json!({"text": "off"})).await.unwrap();
    assert_eq!(res["content"][0]["text"], json!("off"));
    client.read_resource("mem://watched").await.unwrap();
    assert_eq!(read_log(&log), "", "no resources/subscribe while the toggle is off");
}

#[tokio::test]
async fn events_on_pushed_notifications_reach_sink_without_further_requests() {
    let dir = tempfile::tempdir().unwrap();
    let (sink, seen) = collector();
    let pool = McpClientPool::new(config("events", &dir.path().join("sub.log")), timeouts()).with_event_sink(Some(sink));
    let _client = pool.client("ev").await.unwrap();
    // No request after the handshake: events must still be delivered.
    let events = wait_for(&seen, 2).await;
    assert_eq!(events.len(), 2, "{:?}", events);
    assert_eq!(events[0].server, "ev");
    assert_eq!(
        events[0].kind,
        McpEventKind::Message { level: "info".into(), logger: Some("fake".into()), data: json!("EVT-PUSHED") }
    );
    assert_eq!(events[1].kind, McpEventKind::ResourceUpdated { uri: "ev://res".into() });
    assert_eq!(events[0].line(), "MCP ev: [info] fake: EVT-PUSHED");
    assert_eq!(events[1].line(), "MCP ev: resource updated ev://res");
}

#[tokio::test]
async fn events_on_notifications_between_responses_keep_response_pairing() {
    let dir = tempfile::tempdir().unwrap();
    let (sink, seen) = collector();
    let pool = McpClientPool::new(config("events", &dir.path().join("sub.log")), timeouts()).with_event_sink(Some(sink));
    let client = pool.client("ev").await.unwrap();
    for i in 0..3 {
        let text = format!("call-{i}");
        let res = client.call_tool("echo", json!({"text": text})).await.unwrap();
        assert_eq!(res["content"][0]["text"], json!(text));
    }
    // 2 initial pushes + one `notifications/message` before each tools/call response.
    let events = wait_for(&seen, 5).await;
    assert_eq!(events.len(), 5, "{:?}", events);
    assert!(events[2..].iter().all(|e| matches!(e.kind, McpEventKind::Message { .. })));
}

#[tokio::test]
async fn events_on_read_resource_subscribes_once_when_server_supports_it() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("sub.log");
    let (sink, _seen) = collector();
    let pool = McpClientPool::new(config("events", &log), timeouts()).with_event_sink(Some(sink));
    let client = pool.client("ev").await.unwrap();
    for _ in 0..2 {
        let res = client.read_resource("mem://watched").await.unwrap();
        assert_eq!(res["contents"][0]["text"], json!("hello resource"));
    }
    assert_eq!(read_log(&log), "mem://watched\n");
}

#[tokio::test]
async fn events_on_no_subscribe_when_server_lacks_capability() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("sub.log");
    let (sink, _seen) = collector();
    let pool = McpClientPool::new(config("normal", &log), timeouts()).with_event_sink(Some(sink));
    pool.client("ev").await.unwrap().read_resource("mem://watched").await.unwrap();
    assert_eq!(read_log(&log), "");
}

#[test]
fn event_line_is_single_line_and_bounded() {
    let ev = McpEvent::from_notification(
        "s",
        "notifications/message",
        &json!({"level": "warning", "data": {"a": "x\ny"}}),
    )
    .unwrap();
    assert_eq!(ev.line(), r#"MCP s: [warning] {"a":"x\ny"}"#);
    let long = McpEvent::from_notification("s", "notifications/message", &json!({"level": "info", "data": "z".repeat(1000)}))
        .unwrap();
    assert!(!long.line().contains('\n') && long.line().chars().count() <= 260, "{}", long.line());
    assert!(McpEvent::from_notification("s", "notifications/progress", &json!({})).is_none());
}
