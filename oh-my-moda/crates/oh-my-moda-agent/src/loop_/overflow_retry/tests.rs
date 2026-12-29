use super::{reported_tokens, unanswered};
use oh_my_moda_model::traits::Generation;

#[test]
fn reads_both_numbers_from_the_endpoint_error() {
    let text = "HTTP 400: prompt is too long: 250000 tokens > 200000 maximum";
    assert_eq!(reported_tokens(text), Some((250_000, 200_000)));
    for text in ["context_length_exceeded", "too many tokens > limit", "12 tokens > x"] {
        assert_eq!(reported_tokens(text), None, "{text}");
    }
}

#[test]
fn keeps_only_messages_after_the_last_answer() {
    let message = |text: &str| Generation { thinking: Vec::new(), usage: None, text: text.into(), tool_calls: Vec::new() };
    let texts = |kept: Vec<Generation>| kept.into_iter().map(|m| m.text).collect::<Vec<_>>();
    let result = message("\x00TOOL_CALL_ID:t1\nout");
    assert_eq!(texts(unanswered(&[message("sys"), result.clone(), message("new")])), ["new"]);
    assert!(unanswered(&[message("sys"), message("old"), result]).is_empty());
}
