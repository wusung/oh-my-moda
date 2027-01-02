use super::is_bound_rejection;

const PHRASE: &str = "The block is bound to a different conversation";

#[test]
fn sa370_only_a_400_with_the_phrase_counts() {
    let long = format!("{}messages.1.content.0: {PHRASE}.", "x".repeat(500));
    assert!(is_bound_rejection(400, &long));
    assert!(!is_bound_rejection(401, &long));
    assert!(!is_bound_rejection(400, "invalid_request_error: max_tokens"));
}
