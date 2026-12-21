use super::*;
use serde_json::json;

#[test]
fn models_url_appends_v1_only_when_missing() {
    assert_eq!(models_url("http://h:1"), "http://h:1/v1/models");
    assert_eq!(models_url("http://h:1/"), "http://h:1/v1/models");
    assert_eq!(models_url("http://h:1/v1"), "http://h:1/v1/models");
    assert_eq!(models_url("http://h:1/v1/"), "http://h:1/v1/models");
}

#[test]
fn output_field_priority_max_output_tokens_over_max_tokens() {
    let list = json!({"data": [{"id": "m", "max_tokens": 9000, "max_output_tokens": 8192}]});
    assert_eq!(parse_limits(&list, "m").max_output_tokens, Some(8192));
    let list = json!({"data": [{"id": "m", "max_tokens": 9000}]});
    assert_eq!(parse_limits(&list, "m").max_output_tokens, Some(9000));
}

#[test]
fn context_field_priority_context_window_over_max_input_tokens() {
    let list = json!({"data": [{"id": "m", "max_input_tokens": 7000, "context_window": 8000}]});
    assert_eq!(parse_limits(&list, "m").context_window, Some(8000));
    let list = json!({"data": [{"id": "m", "max_input_tokens": 7000}]});
    assert_eq!(parse_limits(&list, "m").context_window, Some(7000));
}

#[test]
fn unknown_model_invalid_values_and_bad_shape_yield_no_limits() {
    let list = json!({"data": [{"id": "other", "max_output_tokens": 8192}]});
    assert_eq!(parse_limits(&list, "m"), ModelLimits::default());
    let list = json!({"data": [{"id": "m", "max_output_tokens": 0, "context_window": "big"}]});
    assert_eq!(parse_limits(&list, "m"), ModelLimits::default());
    assert_eq!(parse_limits(&json!({"models": []}), "m"), ModelLimits::default());
}

#[test]
fn values_beyond_u32_are_clamped() {
    let list = json!({"data": [{"id": "m", "max_output_tokens": 10_000_000_000u64}]});
    assert_eq!(parse_limits(&list, "m").max_output_tokens, Some(u32::MAX));
}

/// cached_limits 只讀快取、不發網路請求；未快取時全部為 None。
#[test]
fn cached_limits_uncached_returns_default() {
    assert_eq!(
        cached_limits("http://127.0.0.1:4000/v1", "no-such-model"),
        ModelLimits::default()
    );
    assert_eq!(cached_limits("http://127.0.0.1:4000/v1", "no-such-model").context_window, None);
    assert_eq!(cached_limits("http://127.0.0.1:4000/v1", "no-such-model").max_output_tokens, None);
}
