use super::*;

fn overloaded(output_started: bool) -> anyhow::Error {
    anyhow::Error::new(StreamApiError {
        error_type: "overloaded_error".into(),
        message: "Overloaded".into(),
        output_started,
    })
}

fn http(status: u16) -> anyhow::Error {
    anyhow::Error::new(HttpStatusError {
        host: "h".into(),
        status,
        snippet: String::new(),
    })
}

#[test]
fn default_backoff_is_1s_then_2s_then_gives_up() {
    let p = RetryPolicy::default();
    let e = overloaded(false);
    assert_eq!(p.next_delay(0, &e), Some(Duration::from_secs(1)));
    assert_eq!(p.next_delay(1, &e), Some(Duration::from_secs(2)));
    assert_eq!(p.next_delay(2, &e), None);
}

#[test]
fn only_overloaded_before_output_and_http_503_529_are_retryable() {
    assert!(is_retryable(&overloaded(false)));
    assert!(!is_retryable(&overloaded(true)));
    assert!(is_retryable(&http(529)));
    assert!(is_retryable(&http(503)));
    assert!(!is_retryable(&http(500)));
    assert!(!is_retryable(&http(400)));
    assert!(!is_retryable(&anyhow::anyhow!("stream ended before message_stop")));
    let other = anyhow::Error::new(StreamApiError {
        error_type: "api_error".into(),
        message: "x".into(),
        output_started: false,
    });
    assert!(!is_retryable(&other));
}
