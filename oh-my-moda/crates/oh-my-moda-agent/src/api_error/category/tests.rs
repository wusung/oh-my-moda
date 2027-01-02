use super::*;
use oh_my_moda_model::error::{ErrorDetail, RetryHints};

fn http(status: u16, error_type: &str) -> anyhow::Error {
    anyhow::Error::new(HttpStatusError {
        host: "stub".to_string(),
        status,
        snippet: String::new(),
        hints: RetryHints { error_type: Some(error_type.to_string()), ..RetryHints::default() },
        detail: ErrorDetail::default(),
    })
}

fn stream(error_type: &str) -> anyhow::Error {
    anyhow::Error::new(StreamApiError { error_type: error_type.to_string(), message: String::new(), output_started: true })
}

fn summary(err: &anyhow::Error) -> (&'static str, Option<u16>, bool) {
    let c = of(err).expect("API 錯誤");
    (c.kind, c.status, c.partial_ok)
}

#[test]
fn http_statuses() {
    let cases = [
        (429, "rate_limit_error", "rate_limit", true),
        (429, "insufficient_quota", "rate_limit", true),
        (500, "api_error", "server_error", true),
        (529, "overloaded_error", "server_error", true),
        (401, "authentication_error", "authentication_failed", false),
        (404, "not_found_error", "model_not_found", false),
        (404, "other", "unknown", false),
        (400, "invalid_request_error", "unknown", false),
    ];
    for (status, error_type, kind, partial_ok) in cases {
        assert_eq!(summary(&http(status, error_type)), (kind, Some(status), partial_ok), "{status} {error_type}");
    }
}

#[test]
fn stream_events() {
    assert_eq!(summary(&stream("overloaded_error")), ("server_error", Some(529), true));
    assert_eq!(summary(&stream("api_error")), ("server_error", Some(500), true));
    assert_eq!(summary(&stream("rate_limit_error")), ("rate_limit", None, true));
    assert_eq!(summary(&stream("invalid_request_error")), ("unknown", None, false));
}

#[test]
fn context_keeps_the_type_and_other_errors_are_not_api_errors() {
    assert_eq!(summary(&http(529, "x").context("gave up")), ("server_error", Some(529), true));
    assert_eq!(of(&anyhow::anyhow!("connection refused")), None);
}
