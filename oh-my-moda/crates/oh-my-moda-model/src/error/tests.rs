use super::*;

fn hints(headers: &[(&'static str, &str)], body: &str) -> RetryHints {
    let mut map = HeaderMap::new();
    for (k, v) in headers {
        map.insert(*k, v.parse().unwrap());
    }
    RetryHints::parse(&map, body)
}

#[test]
fn retry_after_accepts_only_non_negative_integers() {
    for (raw, want) in [
        ("0", Some(0)),
        ("30", Some(30)),
        ("99999999999999999999999", Some(u64::MAX)),
        ("-1", None),
        ("1.5", None),
        ("", None),
        ("Tue, 22 Dec 2026 08:00:00 GMT", None),
    ] {
        assert_eq!(hints(&[("retry-after", raw)], "").retry_after_secs, want, "{raw:?}");
    }
}

#[test]
fn quota_is_decided_by_fields_not_message() {
    for body in [
        r#"{"error":{"details":{"error_code":"enforced_spend_limit_reached"}}}"#,
        r#"{"error":{"type":"insufficient_quota"}}"#,
        r#"{"error":{"code":"insufficient_quota"}}"#,
        r#"{"error":{"type":"budget_exceeded"}}"#,
        r#"{"error":{"code":"budget_exceeded"}}"#,
    ] {
        assert!(hints(&[], body).is_quota_exhausted(), "{body}");
    }
    for body in [r#"{"error":{"type":"rate_limit_error","message":"insufficient_quota budget_exceeded"}}"#, "budget_exceeded", ""] {
        assert!(!hints(&[], body).is_quota_exhausted(), "{body}");
    }
}

#[test]
fn should_retry_header() {
    assert_eq!(hints(&[("x-should-retry", "false")], "").should_retry, Some(false));
    assert_eq!(hints(&[("x-should-retry", "True")], "").should_retry, Some(true));
    assert_eq!(hints(&[], "").should_retry, None);
}

#[test]
fn fallback_status_covers_stream_events_before_output() {
    let event = |error_type: &str, output_started| {
        anyhow::Error::new(StreamApiError { error_type: error_type.into(), message: String::new(), output_started })
    };
    assert_eq!(fallback_status_of(&event("overloaded_error", false)), Some(529));
    assert_eq!(fallback_status_of(&event("api_error", false)), Some(500));
    assert_eq!(fallback_status_of(&event("overloaded_error", true)), None);
    assert_eq!(fallback_status_of(&event("invalid_request_error", false)), None);
}
