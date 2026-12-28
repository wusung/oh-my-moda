use super::*;

#[test]
fn interactive_session_has_no_limit() {
    let r = resolve_with_env(false, false, None, None, None);
    assert_eq!(r.limit_ms, None);
    assert!(!r.explicit);

    // 即使給了 timeout，互動會話也不設時限。
    let r = resolve_with_env(false, false, Some(5000), None, None);
    assert_eq!(r.limit_ms, None);
    assert!(!r.explicit);
}

#[test]
fn text_prompt_default_10_minutes() {
    let r = resolve_with_env(true, true, None, None, None);
    assert_eq!(r.limit_ms, Some(DEFAULT_TEXT_TIMEOUT_MS));
    assert!(!r.explicit);
}

#[test]
fn unattended_default_30_minutes() {
    let r = resolve_with_env(true, false, None, None, None);
    assert_eq!(r.limit_ms, Some(DEFAULT_UNATTENDED_TIMEOUT_MS));
    assert!(!r.explicit);
}

#[test]
fn timeout_override_clamped_to_max() {
    let r = resolve_with_env(true, false, Some(9_000_000), None, None);
    assert_eq!(r.limit_ms, Some(MAX_TIMEOUT_MS));
    assert!(r.explicit);
}

#[test]
fn timeout_under_max_used_as_is() {
    let r = resolve_with_env(true, false, Some(120_000), None, None);
    assert_eq!(r.limit_ms, Some(120_000));
    assert!(r.explicit);
}

#[test]
fn default_env_only_raises() {
    // 低於預設不生效。
    let r = resolve_with_env(true, false, None, Some("1000".to_string()), None);
    assert_eq!(r.limit_ms, Some(DEFAULT_UNATTENDED_TIMEOUT_MS));

    // 高於預設生效，並連帶推高上限。
    let r = resolve_with_env(true, false, None, Some("3600000".to_string()), None);
    assert_eq!(r.limit_ms, Some(3_600_000));
}

#[test]
fn max_env_raises_ceiling() {
    let r = resolve_with_env(true, false, None, None, Some("9000000".to_string()));
    assert_eq!(r.limit_ms, Some(DEFAULT_UNATTENDED_TIMEOUT_MS));
    // 上限已推高，9000000 的 timeout 不再被截到 2 小時。
    let r = resolve_with_env(true, false, Some(9_000_000), None, Some("9000000".to_string()));
    assert_eq!(r.limit_ms, Some(9_000_000));
}

#[test]
fn invalid_env_ignored() {
    let r = resolve_with_env(true, false, None, Some("abc".to_string()), Some("xyz".to_string()));
    assert_eq!(r.limit_ms, Some(DEFAULT_UNATTENDED_TIMEOUT_MS));
    assert_eq!(r.limit_ms, Some(DEFAULT_UNATTENDED_TIMEOUT_MS));
}

#[test]
fn timeout_zero_means_default() {
    let r = resolve_with_env(true, false, Some(0), None, None);
    assert_eq!(r.limit_ms, Some(DEFAULT_UNATTENDED_TIMEOUT_MS));
    assert!(!r.explicit);
}
