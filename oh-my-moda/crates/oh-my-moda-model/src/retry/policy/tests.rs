use super::*;

#[test]
fn max_retries_default_cap_and_invalid() {
    for (raw, want) in [("", 10), ("3", 3), (" 7 ", 7), ("15", 15), ("20", 15), ("99999999999999999999", 15)] {
        assert_eq!(parse_max_retries(raw), Ok(want), "{raw:?}");
    }
    for raw in ["0", "00", "-1", "abc", "1.5", "+3"] {
        let msg = parse_max_retries(raw).unwrap_err();
        assert!(msg.contains(MAX_RETRIES_ENV) && msg.contains(raw) && msg.contains("positive integer"), "{msg}");
    }
}

#[test]
fn backoff_doubles_and_caps_at_32s() {
    let p = RetryPolicy::default();
    let ms: Vec<u128> = (1..=10).map(|n| p.delay(n, None, 0.0).as_millis()).collect();
    assert_eq!(ms, [500, 1000, 2000, 4000, 8000, 16000, 32000, 32000, 32000, 32000]);
    assert_eq!(ms.iter().sum::<u128>(), 159_500);
    assert_eq!(p.delay(1, None, 1.0), Duration::from_millis(625));
}

#[test]
fn retry_after_is_a_floor_and_jitter_only_adds() {
    let p = RetryPolicy::default();
    assert_eq!(p.delay(1, Some(30), 0.0), Duration::from_secs(30));
    assert_eq!(p.delay(1, Some(30), 1.0), Duration::from_millis(37_500));
    assert_eq!(p.delay(7, Some(1), 0.0), Duration::from_secs(32), "基準較大時用基準");
    assert_eq!(p.delay(1, Some(0), 0.0), Duration::from_millis(500));
}
