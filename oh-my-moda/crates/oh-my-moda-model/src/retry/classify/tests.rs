use super::*;
use crate::error::RetryHints;

fn http(status: u16, hints: RetryHints) -> anyhow::Error {
    HttpStatusError { host: "h".into(), status, snippet: String::new(), hints, detail: Default::default() }.into()
}

fn event(error_type: &str) -> anyhow::Error {
    StreamApiError { error_type: error_type.into(), message: "x".into(), output_started: false }.into()
}

fn transport(kind: TransportKind) -> anyhow::Error {
    TransportError { kind, message: "x".into(), header_timeout: None }.into()
}

#[test]
fn http_statuses() {
    for (status, want) in [
        (429, Some(FailureKind::RateLimit)),
        (408, Some(FailureKind::RequestTimeout)),
        (500, Some(FailureKind::Server)),
        (502, Some(FailureKind::Server)),
        (503, Some(FailureKind::Server)),
        (504, Some(FailureKind::Server)),
        (529, Some(FailureKind::Server)),
        (304, None),
        (400, None),
        (401, None),
        (402, None),
        (403, None),
        (404, None),
        (413, None),
    ] {
        assert_eq!(classify(&http(status, RetryHints::default())), want, "{status}");
    }
}

#[test]
fn should_retry_header_only_vetoes() {
    let hint = |v| RetryHints { should_retry: Some(v), ..Default::default() };
    assert_eq!(classify(&http(503, hint(false))), None);
    assert_eq!(classify(&http(429, hint(false))), None);
    assert_eq!(classify(&http(400, hint(true))), None, "true 不會讓不可重試的錯誤變成可重試");
}

#[test]
fn stream_events_and_transport() {
    assert_eq!(classify(&event("overloaded_error")), Some(FailureKind::Server));
    assert_eq!(classify(&event("api_error")), Some(FailureKind::Server));
    assert_eq!(classify(&event("invalid_request_error")), None);
    assert_eq!(classify(&transport(TransportKind::Connection)), Some(FailureKind::Connection));
    assert_eq!(classify(&transport(TransportKind::ReadTimeout)), Some(FailureKind::ReadTimeout));
    assert_eq!(classify(&transport(TransportKind::Certificate)), None);
    assert_eq!(classify(&anyhow::anyhow!("failed to parse response")), None);
}

/// AC-168-43：`error` 與 `error_status` 對應表。
#[test]
fn categories_match_the_event_table() {
    let http = |status| http(status, RetryHints::default());
    for (err, want) in [
        (http(429), ("rate_limit", Some(429))),
        (http(529), ("overloaded", Some(529))),
        (event("overloaded_error"), ("overloaded", Some(529))),
        (http(502), ("server_error", Some(502))),
        (event("api_error"), ("server_error", Some(500))),
        (http(408), ("unknown", Some(408))),
        (transport(TransportKind::Connection), ("unknown", None)),
        (transport(TransportKind::ReadTimeout), ("unknown", None)),
    ] {
        let kind = classify(&err).expect("可重試");
        assert_eq!(category(kind, &err), want, "{err}");
    }
}
