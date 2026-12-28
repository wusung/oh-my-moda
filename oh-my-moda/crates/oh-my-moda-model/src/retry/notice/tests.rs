use super::*;

#[test]
fn line_rounds_seconds_up() {
    let n = RetryNotice { reason: "HTTP 429".into(), delay: Duration::from_millis(625), attempt: 1, max_attempts: 10, ..Default::default() };
    assert_eq!(n.line(n.delay), "HTTP 429 · retrying in 1s · attempt 1/10");
    assert_eq!(n.line(Duration::from_secs(8)), "HTTP 429 · retrying in 8s · attempt 1/10");
    assert_eq!(n.line(Duration::ZERO), "HTTP 429 · retrying in 0s · attempt 1/10");
}
