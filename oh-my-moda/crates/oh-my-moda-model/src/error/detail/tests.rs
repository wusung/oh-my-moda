use super::*;

#[test]
fn message_comes_from_the_whole_body() {
    let long = "中".repeat(300);
    let body = serde_json::json!({"error": {"type": "invalid_request_error", "message": long}}).to_string();
    assert_eq!(ErrorDetail::parse(&body), ErrorDetail::Message(long));
}

#[test]
fn anything_else_keeps_the_body() {
    for body in ["", "<html>", r#"{"detail":"x"}"#, r#"{"error":"x"}"#, r#"{"error":{"message":" "}}"#, r#"{"error":{"message":1}}"#] {
        assert_eq!(ErrorDetail::parse(body), ErrorDetail::Body(body.to_string()));
    }
    assert_eq!(ErrorDetail::parse(&"字".repeat(9000)), ErrorDetail::Body("字".repeat(KEEP_CHARS)));
}
