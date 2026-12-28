use super::*;

#[test]
fn anthropic_and_openai_patterns_match_case_insensitively() {
    assert!(is_overflow_text("invalid_request_error: Prompt is too long: 250000 tokens"));
    assert!(is_overflow_text("{\"code\":\"CONTEXT_LENGTH_EXCEEDED\"}"));
}

#[test]
fn litellm_and_nim_variants_match() {
    assert!(is_overflow_text("litellm.ContextWindowExceededError: maximum context length is 8192"));
    assert!(is_overflow_text("litellm.BadRequestError: ContextWindowExceededError"));
    assert!(is_overflow_text("Nvidia_nimException: Input is longer than the Maximum context window"));
}

#[test]
fn unrelated_400_does_not_match() {
    assert!(!is_overflow_text("invalid model name: gpt-x"));
    assert!(!is_overflow_text("nvidia_nimexception: bad tool schema"));
}

#[test]
fn http_error_uses_full_body_flag_beyond_snippet() {
    let hints = crate::error::RetryHints { context_overflow: true, ..Default::default() };
    let err: anyhow::Error = HttpStatusError {
        host: "h".into(),
        status: 400,
        snippet: "x".repeat(200),
        hints,
        detail: Default::default(),
    }
    .into();
    assert!(is_overflow(&err));
}

#[test]
fn http_error_without_pattern_is_not_overflow() {
    let err: anyhow::Error = HttpStatusError {
        host: "h".into(),
        status: 400,
        snippet: "bad request".into(),
        hints: Default::default(),
        detail: Default::default(),
    }
    .into();
    assert!(!is_overflow(&err));
}
