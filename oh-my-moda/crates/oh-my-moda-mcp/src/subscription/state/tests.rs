use super::*;

fn event_value(id: &str, cursor: Option<&str>) -> Value {
    let mut data = serde_json::json!({
        "eventId": id,
        "name": "build.finished",
        "timestamp": "2026-12-31T00:00:00Z",
        "data": {},
    });
    if let Some(c) = cursor {
        data.as_object_mut().unwrap().insert("cursor".to_string(), Value::String(c.to_string()));
    }
    data
}

#[test]
fn params_uses_null_cursor_when_none() {
    let mut state = State::new("build.finished".to_string(), serde_json::json!({}));
    let params = state.params();
    assert_eq!(params["name"], "build.finished");
    assert!(params["cursor"].is_null());
}

#[test]
fn active_first_time_sends_active() {
    let mut state = State::new("ev".to_string(), Value::Null);
    let signal = state.notification(
        "active",
        &serde_json::json!({"cursor": "c1", "heartbeatMs": 15000}),
    );
    assert!(matches!(signal, Signal::Update(EventUpdate::Active)));
    assert_eq!(state.cursor.as_deref(), Some("c1"));
    assert_eq!(state.heartbeat, Duration::from_secs(15));
}

#[test]
fn active_truncated_with_cursor_sends_gap() {
    let mut state = State::new("ev".to_string(), Value::Null);
    state.cursor = Some("c0".to_string());
    state.confirmed = true;
    let signal = state.notification(
        "active",
        &serde_json::json!({"cursor": "c9", "truncated": true}),
    );
    assert!(matches!(signal, Signal::Update(EventUpdate::Gap)));
}

#[test]
fn active_not_first_sends_nothing() {
    let mut state = State::new("ev".to_string(), Value::Null);
    state.confirmed = true;
    let signal = state.notification("active", &serde_json::json!({"cursor": "c1"}));
    assert!(matches!(signal, Signal::Nothing));
}

#[test]
fn event_dedup_by_event_id() {
    let mut state = State::new("ev".to_string(), Value::Null);
    let e1 = event_value("e1", Some("c1"));
    assert!(matches!(state.event(&e1), Signal::Update(_)));
    assert!(matches!(state.event(&e1), Signal::Nothing));
}

#[test]
fn event_without_id_always_sent() {
    let mut state = State::new("ev".to_string(), Value::Null);
    let e = serde_json::json!({"name": "ev", "data": {}});
    assert!(matches!(state.event(&e), Signal::Update(_)));
    assert!(matches!(state.event(&e), Signal::Update(_)));
}

#[test]
fn seen_capacity_256_drops_oldest() {
    let mut state = State::new("ev".to_string(), Value::Null);
    for i in 0..260 {
        let e = event_value(&format!("e{i}"), None);
        assert!(matches!(state.event(&e), Signal::Update(_)));
    }
    assert_eq!(state.seen.len(), 256);
    assert!(!state.seen.contains(&"e0".to_string()));
    assert!(state.seen.contains(&"e259".to_string()));
}

#[test]
fn heartbeat_only_updates_cursor() {
    let mut state = State::new("ev".to_string(), Value::Null);
    state.cursor = Some("c0".to_string());
    let signal = state.notification("heartbeat", &serde_json::json!({"cursor": "c5"}));
    assert!(matches!(signal, Signal::Nothing));
    assert_eq!(state.cursor.as_deref(), Some("c5"));
}

#[test]
fn error_and_terminated() {
    let mut state = State::new("ev".to_string(), Value::Null);
    let err = serde_json::json!({"code": -32024, "message": "Forbidden"});
    assert!(matches!(
        state.notification("error", &serde_json::json!({"error": err})),
        Signal::Error(_)
    ));
    assert!(matches!(
        state.notification("terminated", &serde_json::json!({"error": err})),
        Signal::Terminated(_)
    ));
}

#[test]
fn page_first_success_sends_active() {
    let mut state = State::new("ev".to_string(), Value::Null);
    let result = serde_json::json!({
        "events": [event_value("e1", Some("c1"))],
        "cursor": "c1",
        "hasMore": false,
        "nextPollMs": 5000,
    });
    let page = state.page(&result);
    assert_eq!(page.updates.len(), 2);
    assert!(matches!(page.updates[0], EventUpdate::Active));
    assert!(matches!(page.updates[1], EventUpdate::Event(_)));
    assert_eq!(page.wait, Duration::from_secs(5));
}

#[test]
fn page_has_more_with_events_waits_zero() {
    let mut state = State::new("ev".to_string(), Value::Null);
    state.confirmed = true;
    let result = serde_json::json!({
        "events": [event_value("e1", Some("c1"))],
        "cursor": "c1",
        "hasMore": true,
        "nextPollMs": 60000,
    });
    let page = state.page(&result);
    assert_eq!(page.wait, Duration::ZERO);
}

#[test]
fn page_truncated_with_cursor_sends_gap() {
    let mut state = State::new("ev".to_string(), Value::Null);
    state.confirmed = true;
    state.cursor = Some("c0".to_string());
    let result = serde_json::json!({
        "events": [event_value("e1", Some("c1"))],
        "cursor": "c1",
        "truncated": true,
    });
    let page = state.page(&result);
    assert!(matches!(page.updates[0], EventUpdate::Gap));
}

#[test]
fn page_cursor_cleared_on_null() {
    let mut state = State::new("ev".to_string(), Value::Null);
    state.cursor = Some("c0".to_string());
    state.confirmed = true;
    let result = serde_json::json!({"events": [], "cursor": null, "hasMore": false});
    let _page = state.page(&result);
    assert_eq!(state.cursor, None);
}

#[test]
fn page_next_poll_ms_clamped() {
    let mut state = State::new("ev".to_string(), Value::Null);
    state.confirmed = true;
    let result = serde_json::json!({
        "events": [],
        "cursor": null,
        "hasMore": false,
        "nextPollMs": 100,
    });
    let page = state.page(&result);
    assert_eq!(page.wait, Duration::from_secs(1));
}
