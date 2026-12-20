use super::*;

fn limits(out: Option<u32>, ctx: Option<u32>) -> ModelLimits {
    ModelLimits { max_output_tokens: out, context_window: ctx }
}

#[test]
fn default_without_limits_is_32000() {
    assert_eq!(default_from_limits(limits(None, None)), 32_000);
}

#[test]
fn list_output_limit_is_used_and_never_exceeds_context() {
    assert_eq!(default_from_limits(limits(Some(8192), None)), 8192);
    assert_eq!(default_from_limits(limits(Some(8192), Some(16_000))), 8192);
    assert_eq!(default_from_limits(limits(Some(64_000), Some(16_000))), 16_000);
}

#[test]
fn context_only_caps_fallback_at_half_context() {
    assert_eq!(default_from_limits(limits(None, Some(8000))), 4000);
    assert_eq!(default_from_limits(limits(None, Some(200_000))), 32_000);
    assert_eq!(default_from_limits(limits(None, Some(1))), 1);
}
