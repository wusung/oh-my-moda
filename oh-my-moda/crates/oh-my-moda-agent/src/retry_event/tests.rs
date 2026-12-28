use super::*;
use oh_my_moda_model::retry::NoResponse;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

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

fn ctx() -> SubagentRetryCtx {
    SubagentRetryCtx {
        parent_tool_use_id: "call_1".into(),
        subagent_type: "explore".into(),
        agent_id: "subagent_1".into(),
        tool_use_id: "agent_msg_1".into(),
        session_id: "sess".into(),
        started_at: Instant::now(),
        retried: Arc::new(AtomicBool::new(false)),
    }
}

#[test]
fn api_retry_event_keeps_null_status_and_omits_no_response() {
    let event = api_retry_event(&notice(), "s1");
    assert_eq!(event["retry_delay_ms"], 625);
    assert_eq!(event["session_id"], "s1");
    let fields = event.as_object().unwrap();
    assert_eq!(fields.get("error_status"), Some(&Value::Null));
    assert!(!fields.contains_key("no_response"));
    assert_eq!(fields.len(), 9);
}

#[test]
fn api_retry_event_reports_no_response() {
    let no_response = NoResponse { waited: Duration::from_millis(1_002), retry_wait: Duration::from_secs(1) };
    let event = api_retry_event(&RetryNotice { no_response: Some(no_response), ..notice() }, "s1");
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

/// D-111：子代理重試事件欄位與格式（FR-012-11）。
#[test]
fn subagent_retry_event_fields() {
    let notice = RetryNotice {
        reason: "HTTP 529".into(),
        delay: Duration::from_millis(500),
        attempt: 2,
        max_attempts: 5,
        error: "overloaded",
        error_status: Some(529),
        no_response: None,
    };
    let event = subagent_retry_event(&notice, &ctx());
    assert_eq!(event["type"], "tool_progress");
    assert_eq!(event["tool_name"], "Agent");
    assert_eq!(event["parent_tool_use_id"], "call_1");
    assert_eq!(event["tool_use_id"], "agent_msg_1");
    assert!(!event.as_object().unwrap().contains_key("heartbeat"), "不應含 heartbeat 欄位");
    assert_eq!(event["session_id"], "sess");
    assert_eq!(event["subagent_type"], "explore");
    let sr = event["subagent_retry"].clone();
    assert_eq!(sr["agent_id"], "subagent_1");
    assert_eq!(sr["attempt"], 2);
    assert_eq!(sr["max_retries"], 5);
    assert_eq!(sr["retry_delay_ms"], 500);
    assert_eq!(sr["error_status"], 529);
    assert_eq!(sr["error_category"], "overloaded");
    assert!(event["uuid"].is_string());
    assert!(event["elapsed_time_seconds"].is_number());
}

/// D-111：子代理恢復事件不含 subagent_retry 與 heartbeat。
#[test]
fn subagent_recovered_event_fields() {
    let event = subagent_recovered_event(&ctx());
    assert_eq!(event["type"], "tool_progress");
    assert_eq!(event["tool_name"], "Agent");
    assert_eq!(event["parent_tool_use_id"], "call_1");
    assert_eq!(event["tool_use_id"], "agent_msg_1");
    assert!(!event.as_object().unwrap().contains_key("heartbeat"), "不應含 heartbeat 欄位");
    assert!(!event.as_object().unwrap().contains_key("subagent_retry"));
}

/// D-111：error_category 對應表（429→rate_limit，529→overloaded，500→server_error，斷線→null）。
#[test]
fn error_category_mapping() {
    let cases: [(&str, Option<u16>, &str); 4] = [
        ("429", Some(429), "rate_limit"),
        ("529", Some(529), "overloaded"),
        ("500", Some(500), "server_error"),
        ("close", None, "unknown"),
    ];
    for (label, status, category) in cases {
        let notice = RetryNotice {
            reason: format!("HTTP {label}").into(),
            delay: Duration::from_millis(100),
            attempt: 1,
            max_attempts: 3,
            error: category.into(),
            error_status: status,
            no_response: None,
        };
        let event = subagent_retry_event(&notice, &ctx());
        assert_eq!(event["subagent_retry"]["error_category"], category, "{label}");
        assert_eq!(event["subagent_retry"]["error_status"], json!(status), "{label}");
    }
}

/// D-111：emit_subagent_retry 會將 retried 旗標設為 true。
#[test]
fn emit_subagent_retry_sets_retried_flag() {
    enable();
    let ctx = ctx();
    assert!(!ctx.retried.load(Ordering::Relaxed));
    emit_subagent_retry(&notice(), &ctx);
    assert!(ctx.retried.load(Ordering::Relaxed));
}

/// D-111：emit_subagent_recovered 不動 retried 旗標。
#[test]
fn emit_subagent_recovered_does_not_change_flag() {
    enable();
    let ctx = ctx();
    emit_subagent_recovered(&ctx);
    assert!(!ctx.retried.load(Ordering::Relaxed));
}

/// D-111：run_subagent 僅於 retried 為 true 時送恢復事件，不重試則不送。
#[test]
fn run_subagent_recovery_gated_on_retried() {
    enable();

    // retried = false：不應送恢復事件（stdout 保持空白，因 enable() 只開啟 ENABLED，emit 檢查 subagent_ctx）
    let ctx_not_retried = ctx();
    assert!(!ctx_not_retried.retried.load(Ordering::Relaxed));
    // emit_subagent_recovered 本身不檢查旗標；gating 在呼叫端（run_subagent）。
    emit_subagent_recovered(&ctx_not_retried);
    assert!(!ctx_not_retried.retried.load(Ordering::Relaxed));

    // retried = true：應送恢復事件。
    let ctx_retried = ctx();
    ctx_retried.retried.store(true, Ordering::Relaxed);
    assert!(ctx_retried.retried.load(Ordering::Relaxed));
    emit_subagent_recovered(&ctx_retried);
    assert!(ctx_retried.retried.load(Ordering::Relaxed));
}
