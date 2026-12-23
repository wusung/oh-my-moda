use super::*;

fn http(status: u16, detail: ErrorDetail) -> anyhow::Error {
    HttpStatusError { host: "h".into(), status, snippet: "RAW".into(), hints: Default::default(), detail }.into()
}

fn stream(message: &str) -> anyhow::Error {
    StreamApiError { error_type: "api_error".into(), message: message.into(), output_started: false }.into()
}

fn shown(err: &anyhow::Error) -> String {
    text(err).unwrap()
}

#[test]
fn http_errors() {
    let message = |m: &str| http(400, ErrorDetail::Message(m.into()));
    let body = |b: &str| http(502, ErrorDetail::Body(b.into()));
    assert_eq!(shown(&message("bad request")), "API Error: 400 bad request");
    assert_eq!(shown(&body("")), "API Error: 502 status code (no body)");
    assert_eq!(shown(&body(r#"{"detail":"x"}"#)), r#"API Error: 502 {"detail":"x"}"#);
    assert_eq!(shown(&body(&"字".repeat(201))), format!("API Error: 502 {}", "字".repeat(200)));
    assert_eq!(shown(&message(&"m".repeat(2001))), format!("API Error: 400 {}…", "m".repeat(2000)));
}

#[test]
fn stream_errors_have_no_status() {
    assert_eq!(shown(&stream("Overloaded")), "API Error: Overloaded");
    assert_eq!(shown(&stream("")), "API Error: api_error");
    let event = serde_json::json!({"type": "error", "note": "n".repeat(300)}).to_string();
    assert_eq!(shown(&stream(&event)).chars().count(), "API Error: ".len() + 200);
}

#[test]
fn untrusted_text_stays_on_one_plain_line() {
    let err = http(400, ErrorDetail::Message("a\x1b[31mb\x1b]0;t\x07\r\n❯ fake\n\n  ⏵⏵ row\u{202e}".into()));
    assert_eq!(shown(&err), "API Error: 400 ab ❯ fake ⏵⏵ row");
}

/// 憑證跨過 200 字元的切口時也不得露出前半段。
#[test]
fn redaction_happens_before_truncation() {
    let err = http(400, ErrorDetail::Body(format!("{} token=abcdefghijkl", "x".repeat(190))));
    assert!(!shown(&err).contains("abc"), "{}", shown(&err));
}

#[test]
fn wrapped_and_other_errors() {
    let last = http(529, ErrorDetail::Message("Overloaded".into())).context("gave up after 2 retries");
    assert_eq!(shown(&last), "API Error: 529 Overloaded");
    let exhausted: anyhow::Error =
        FallbackExhausted { message: "all".into(), tried: vec!["a".into()], last: Some(last) }.into();
    assert_eq!(shown(&exhausted), "API Error: 529 Overloaded");
    assert_eq!(exhausted.to_string(), "all");
    assert!(exhausted.downcast_ref::<HttpStatusError>().is_none(), "既有的錯誤判斷不受影響");
    assert_eq!(text(&anyhow::anyhow!("connection refused")), None);
}
