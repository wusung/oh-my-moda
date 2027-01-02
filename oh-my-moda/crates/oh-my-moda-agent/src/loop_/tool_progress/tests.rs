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
    let beat = Heartbeat { interval: Duration::from_millis(20), ..Heartbeat::new(&call, "sess") };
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
    let beat = Heartbeat { interval: Duration::from_secs(60), ..Heartbeat::new(&call, "sess") };
    let work = tokio::time::sleep(Duration::from_millis(5));
    beat.during(&mut sink, work).await;
    assert!(events.lock().unwrap().is_empty());
    assert_eq!(beat.during(&mut None, async { 7 }).await, 7);
}

/// REQ-129：第 30、60 秒各一則；兩個 20 秒的 hook 共用一個計時器只有一則；逾時（40 秒）後不再送。
#[tokio::test(start_paused = true)]
async fn one_timer_per_hook_event() {
    for (seconds, limit, expected) in [(vec![75], 99, vec![30, 60]), (vec![20, 20], 99, vec![30]), (vec![2], 99, vec![]), (vec![80], 40, vec![30])] {
        let (events, mut sink) = recording();
        let beat = Heartbeat { interval: Duration::from_secs(30), ..Heartbeat::for_hook("Stop", "p1", "sess") };
        let hooks = async {
            for s in &seconds {
                tokio::time::sleep(Duration::from_secs(*s)).await;
            }
        };
        let _ = beat.during(&mut sink, tokio::time::timeout(Duration::from_secs(limit), hooks)).await;
        let events = events.lock().unwrap();
        let elapsed: Vec<u64> = events.iter().filter_map(|e| e["elapsed_time_seconds"].as_u64()).collect();
        assert_eq!(elapsed, expected, "{seconds:?}");
        for (n, event) in events.iter().enumerate() {
            assert_eq!(event["tool_use_id"], format!("hook-Stop-p1-heartbeat-{n}"));
            assert_eq!((&event["tool_name"], &event["parent_tool_use_id"]), (&json!("Stop"), &json!("p1")));
        }
    }
}
