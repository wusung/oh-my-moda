use super::*;

// env::set_var / remove_var 在此工具鏈為 unsafe；測試內單一執行緒設定後立即移除，包成安全 helper。
fn set_env(var: &str, val: &str) {
    unsafe { std::env::set_var(var, val); }
}
fn unset_env(var: &str) {
    unsafe { std::env::remove_var(var); }
}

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
    let ms: Vec<u128> = (1..=10).map(|n| p.delay(n, None, 0.0, false).as_millis()).collect();
    assert_eq!(ms, [500, 1000, 2000, 4000, 8000, 16000, 32000, 32000, 32000, 32000]);
    assert_eq!(ms.iter().sum::<u128>(), 159_500);
    assert_eq!(p.delay(1, None, 1.0, false), Duration::from_millis(625));
}

#[test]
fn retry_after_is_a_floor_and_jitter_only_adds() {
    let p = RetryPolicy::default();
    assert_eq!(p.delay(1, Some(30), 0.0, false), Duration::from_secs(30));
    assert_eq!(p.delay(1, Some(30), 1.0, false), Duration::from_millis(37_500));
    assert_eq!(p.delay(7, Some(1), 0.0, false), Duration::from_secs(32), "基準較大時用基準");
    assert_eq!(p.delay(1, Some(0), 0.0, false), Duration::from_millis(500));
}

#[test]
fn overloaded_delay_ms_parse_valid_and_invalid() {
    // 合法邊界與中間值。
    assert_eq!(parse_overloaded_delay_ms("500", OVERLOADED_BASE_MIN_MS, OVERLOADED_BASE_MAX_MS), Ok(500));
    assert_eq!(
        parse_overloaded_delay_ms("32000", OVERLOADED_BASE_MIN_MS, OVERLOADED_BASE_MAX_MS),
        Ok(OVERLOADED_BASE_MAX_MS)
    );
    assert_eq!(
        parse_overloaded_delay_ms("300000", OVERLOADED_MAX_MIN_MS, OVERLOADED_MAX_MAX_MS),
        Ok(OVERLOADED_MAX_MAX_MS)
    );
    // 低於下限、高於上限、非純數字、空字串、0 均視為無效。
    assert!(parse_overloaded_delay_ms("100", OVERLOADED_BASE_MIN_MS, OVERLOADED_BASE_MAX_MS).is_err());
    assert!(parse_overloaded_delay_ms("400000", OVERLOADED_MAX_MIN_MS, OVERLOADED_MAX_MAX_MS).is_err());
    assert!(parse_overloaded_delay_ms("abc", OVERLOADED_BASE_MIN_MS, OVERLOADED_BASE_MAX_MS).is_err());
    assert!(parse_overloaded_delay_ms("0", OVERLOADED_BASE_MIN_MS, OVERLOADED_BASE_MAX_MS).is_err());
    assert!(parse_overloaded_delay_ms("", OVERLOADED_BASE_MIN_MS, OVERLOADED_BASE_MAX_MS).is_err());
}

#[test]
fn overloaded_delay_from_env_invalid_uses_default_not_clamped() {
    // MAX=400000 超出上限：不截斷為 300000，回預設 32000。
    set_env(OVERLOADED_MAX_DELAY_ENV, "400000");
    let d = overloaded_delay_from_env(
        OVERLOADED_MAX_DELAY_ENV,
        DEFAULT_OVERLOADED_MAX_DELAY,
        OVERLOADED_MAX_MIN_MS,
        OVERLOADED_MAX_MAX_MS,
    );
    assert_eq!(d, DEFAULT_OVERLOADED_MAX_DELAY);
    unset_env(OVERLOADED_MAX_DELAY_ENV);

    // BASE=abc / 100 / 0 均回預設 500。
    for raw in ["abc", "100", "0"] {
        set_env(OVERLOADED_BASE_DELAY_ENV, raw);
        let d = overloaded_delay_from_env(
            OVERLOADED_BASE_DELAY_ENV,
            DEFAULT_OVERLOADED_BASE_DELAY,
            OVERLOADED_BASE_MIN_MS,
            OVERLOADED_BASE_MAX_MS,
        );
        assert_eq!(d, DEFAULT_OVERLOADED_BASE_DELAY, "raw={raw:?}");
        unset_env(OVERLOADED_BASE_DELAY_ENV);
    }
}

#[test]
fn from_env_reads_overloaded_delay_env() {
    set_env(OVERLOADED_BASE_DELAY_ENV, "2000");
    set_env(OVERLOADED_MAX_DELAY_ENV, "64000");
    let p = RetryPolicy::from_env();
    assert_eq!(p.overloaded_base_delay, Duration::from_millis(2000));
    assert_eq!(p.overloaded_max_delay, Duration::from_millis(64000));
    // 非 overloaded 基準與上限不受這兩個變數影響。
    assert_eq!(p.base_delay, BASE_DELAY);
    assert_eq!(p.max_delay, MAX_DELAY);
    unset_env(OVERLOADED_BASE_DELAY_ENV);
    unset_env(OVERLOADED_MAX_DELAY_ENV);
}

#[test]
fn overloaded_delay_uses_custom_base_and_max() {
    // AC-168-32：BASE=2000、MAX=64000，持續 529 → 2、4、8、16、32、64、64 秒（無抖動）。
    let p = RetryPolicy {
        overloaded_base_delay: Duration::from_millis(2000),
        overloaded_max_delay: Duration::from_millis(64000),
        ..RetryPolicy::default()
    };
    let ms: Vec<u128> = (1..=7).map(|n| p.delay(n, None, 0.0, true).as_millis()).collect();
    assert_eq!(ms, [2000, 4000, 8000, 16000, 32000, 64000, 64000]);
    // 同一策略下 503（非 overloaded）仍用預設 0.5、1、2 秒起。
    let ms2: Vec<u128> = (1..=7).map(|n| p.delay(n, None, 0.0, false).as_millis()).collect();
    assert_eq!(ms2, [500, 1000, 2000, 4000, 8000, 16000, 32000]);
}
