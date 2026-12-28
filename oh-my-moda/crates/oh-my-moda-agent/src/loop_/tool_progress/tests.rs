//! D-111 單元測試：`tool_progress` 心跳（REQ-012 FR-012-11）。
//! 不跑 cargo 整合；僅驗證 Heartbeat 邏輯。

use super::{EventSink, Heartbeat};
use oh_my_moda_model::traits::ToolCall;
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};
use std::time::Duration;

type Events = Arc<Mutex<Vec<Value>>>;

fn recording() -> (Events, Option<EventSink>) {
    let events = Events::default();
    let seen = events.clone();
    (events, Some(Box::new(move |event| seen.lock().unwrap().push(event))))
}

fn call() -> ToolCall {
    ToolCall { id: "call_1".to_string(), name: "bash".to_string(), args: json!({"command": "MARK"}) }
}

/// AC-012-14：依序編號，指回該次工具呼叫，不含工具參數。
#[tokio::test]
async fn sends_numbered_heartbeats_while_the_tool_runs() {
    let (events, mut sink) = recording();
    let call = call();
    let beat = Heartbeat { call: &call, session_id: "sess", interval: Duration::from_millis(20) };
    let work = async {
        while events.lock().unwrap().len() < 2 {
            tokio::time::sleep(Duration::from_millis(1)).await;
        }
        "done"
    };
    assert_eq!(beat.during(&mut sink, work).await, "done");

    let events = events.lock().unwrap();
    for (n, event) in events.iter().take(2).enumerate() {
        assert_eq!(event["type"], "tool_progress");
        assert_eq!(event["tool_use_id"], format!("call_1-heartbeat-{n}"));
        assert_eq!((&event["tool_name"], &event["parent_tool_use_id"]), (&json!("bash"), &json!("call_1")));
        assert_eq!((&event["heartbeat"], &event["session_id"]), (&json!(true), &json!("sess")));
        assert!(event["elapsed_time_seconds"].is_number() && event["uuid"].is_string());
        assert!(!event.to_string().contains("MARK"));
    }
    assert_ne!(events[0]["uuid"], events[1]["uuid"]);
}

/// AC-012-15：間隔內結束的工具沒有心跳；沒有 sink 時照常完成。
#[tokio::test]
async fn short_tools_send_nothing() {
    let (events, mut sink) = recording();
    let call = call();
    let beat = Heartbeat { call: &call, session_id: "sess", interval: Duration::from_secs(60) };
    let work = tokio::time::sleep(Duration::from_millis(5));
    beat.during(&mut sink, work).await;
    assert!(events.lock().unwrap().is_empty());
    assert_eq!(beat.during(&mut None, async { 7 }).await, 7);
}
