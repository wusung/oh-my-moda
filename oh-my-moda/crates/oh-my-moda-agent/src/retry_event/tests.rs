use super::*;
use oh_my_moda_model::retry::NoResponse;
use std::time::Duration;

fn notice() -> RetryNotice {
    RetryNotice {
        reason: "read timeout".into(),
        delay: Duration::from_millis(625),
        attempt: 1,
        max_attempts: 1,
        error: "unknown",
        error_status: None,
        no_response: None,
    }
}

#[test]
fn event_keeps_null_status_and_omits_no_response() {
    let event = event(&notice(), "s1");
    assert_eq!(event["retry_delay_ms"], 625);
    assert_eq!(event["session_id"], "s1");
    let fields = event.as_object().unwrap();
    assert_eq!(fields.get("error_status"), Some(&Value::Null));
    assert!(!fields.contains_key("no_response"));
    assert_eq!(fields.len(), 9);
}

#[test]
fn event_reports_no_response() {
    let no_response = NoResponse { waited: Duration::from_millis(1_002), retry_wait: Duration::from_secs(1) };
    let event = event(&RetryNotice { no_response: Some(no_response), ..notice() }, "s1");
    assert_eq!(event["no_response"], json!({"waited_ms": 1002, "retry_wait_ms": 1000}));
}

/// 沒有標記（輔助呼叫）與標記為 `None`（subagent）都不送；subagent 不沿用外層的標記。
#[tokio::test]
async fn only_main_requests_have_a_session() {
    assert_eq!(main_session(), None);
    let main = main_request(Some("s1".into()), async { main_session() }).await;
    assert_eq!(main.as_deref(), Some("s1"));
    let nested = main_request(Some("s1".into()), main_request(None, async { main_session() })).await;
    assert_eq!(nested, None);
}
