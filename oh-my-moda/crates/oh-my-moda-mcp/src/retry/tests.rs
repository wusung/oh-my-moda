use super::*;
use chrono::TimeZone;

fn now() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(1994, 11, 6, 8, 49, 0).unwrap()
}

#[test]
fn retry_after_accepts_seconds_and_http_dates() {
    assert_eq!(parse_retry_after("3", now()), Some(Duration::from_secs(3)));
    assert_eq!(parse_retry_after(" 0 ", now()), Some(Duration::ZERO));
    assert_eq!(parse_retry_after("Sun, 06 Nov 1994 08:49:37 GMT", now()), Some(Duration::from_secs(37)));
    assert_eq!(parse_retry_after("Sun, 06 Nov 1994 08:48:00 GMT", now()), Some(Duration::ZERO));
    assert_eq!(parse_retry_after("soon", now()), None);
    assert_eq!(parse_retry_after("-1", now()), None);
}

#[test]
fn transient_wait_is_capped_and_strip_restores_the_error() {
    let err = transient(anyhow::anyhow!("boom"), Cause::Server, Some(Duration::from_secs(120)));
    let inner = err.downcast_ref::<Transient>().unwrap();
    assert_eq!(inner.retry_after, Some(MAX_RETRY_AFTER));
    assert_eq!(err.to_string(), "boom");
    assert_eq!(strip(err).to_string(), "boom");
    assert_eq!(strip(anyhow::anyhow!("plain")).to_string(), "plain");
}

#[test]
fn discovery_does_not_retry_rate_limits_or_timeouts() {
    assert!(Policy::Startup.retries(Cause::RateLimited));
    assert!(Policy::Startup.retries(Cause::Timeout));
    assert!(!Policy::Discovery.retries(Cause::RateLimited));
    assert!(!Policy::Discovery.retries(Cause::Timeout));
    assert!(Policy::Discovery.retries(Cause::Disconnect));
    assert!(!Policy::Startup.retries(Cause::Disconnect));
}
