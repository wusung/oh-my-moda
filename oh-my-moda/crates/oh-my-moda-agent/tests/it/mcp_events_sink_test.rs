//! SA-267: the session event sink exists only when `mcpEventSubscriptions` is on.

use oh_my_moda_agent::tool::mcp_events::sink_if;
use oh_my_moda_mcp::McpEvent;
use serde_json::json;
use crate::tool;

#[test]
fn sink_is_absent_when_subscriptions_are_off() {
    assert!(sink_if(false).is_none());
}

#[test]
fn sink_accepts_events_when_subscriptions_are_on() {
    let sink = sink_if(true).expect("sink when enabled");
    let ev = McpEvent::from_notification("srv", "notifications/resources/updated", &json!({"uri": "x://y"})).unwrap();
    sink(ev); // writes one line to stderr
}
