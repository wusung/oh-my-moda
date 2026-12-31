use super::*;

fn transport(kind: TransportKind) -> anyhow::Error {
    anyhow::Error::new(TransportError { kind, message: "x".to_string(), header_timeout: None })
}

fn api(error_type: &str) -> anyhow::Error {
    anyhow::Error::new(StreamApiError {
        error_type: error_type.to_string(),
        message: "x".to_string(),
        output_started: true,
    })
}

#[test]
fn lost_connections_timeouts_and_server_errors_are_interruptions() {
    assert!(is_interruption(&transport(TransportKind::Connection)));
    assert!(is_interruption(&transport(TransportKind::ReadTimeout)));
    assert!(is_interruption(&api("overloaded_error")));
    assert!(is_interruption(&api("api_error")));
}

#[test]
fn other_errors_are_not_interruptions() {
    assert!(!is_interruption(&transport(TransportKind::Certificate)));
    assert!(!is_interruption(&transport(TransportKind::Other)));
    assert!(!is_interruption(&api("invalid_request_error")));
    assert!(!is_interruption(&anyhow::anyhow!("x")));
}
