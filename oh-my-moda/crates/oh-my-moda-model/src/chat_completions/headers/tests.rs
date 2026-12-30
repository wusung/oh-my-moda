use super::*;

#[test]
fn forbidden_headers_are_rejected_case_insensitive() {
    for name in [
        "Authorization",
        "AUTHORIZATION",
        "Host",
        "HOST",
        "Content-Type",
        "CONTENT-TYPE",
        "User-Agent",
        "USER-AGENT",
        "Connection",
        "CONNECTION",
        "Transfer-Encoding",
        "Content-Length",
    ] {
        let err = ExtraHeaders::parse(name, "x").unwrap_err();
        assert_eq!(err.name, name, "{name} 應被拒絕");
        assert!(err.to_string().contains(name));
        // Debug 與 Display 不得印出值
        assert!(!format!("{err:?}").contains("x"));
        assert!(!format!("{err}").contains("x"));
    }
}

#[test]
fn newline_in_name_or_value_is_rejected() {
    let err = ExtraHeaders::parse("X-Key", "a\nb").unwrap_err();
    assert_eq!(err.name, "X-Key");
    assert!(err.to_string().contains("value"));
    let err = ExtraHeaders::parse("X\nKey", "a").unwrap_err();
    assert_eq!(err.name, "X\nKey");
    let err = ExtraHeaders::parse("X-Key", "a\r\nb").unwrap_err();
    assert_eq!(err.name, "X-Key");
}

#[test]
fn invalid_name_is_rejected() {
    let err = ExtraHeaders::parse("Bad Name", "x").unwrap_err();
    assert_eq!(err.name, "Bad Name");
    let err = ExtraHeaders::parse("", "x").unwrap_err();
    assert_eq!(err.name, "");
}

#[test]
fn valid_header_is_stored_lowercase() {
    let h = ExtraHeaders::parse("X-Team", "value").unwrap();
    assert_eq!(h.inner, vec![("x-team".into(), "value".into())]);
}

#[test]
fn multiple_headers_are_kept() {
    let mut h = ExtraHeaders::new();
    h.insert("X-One", "1").unwrap();
    h.insert("X-Two", "2").unwrap();
    assert_eq!(h.inner.len(), 2);
}

#[test]
fn apply_adds_user_agent_and_headers() {
    let h = ExtraHeaders::parse("X-Team", "v").unwrap();
    let client = reqwest::Client::new();
    let request = client.get("http://example.com/chat/completions");
    let request = h.apply(request, "0.12.0");
    let built = request.build().unwrap();
    let headers = built.headers();
    assert_eq!(headers.get("user-agent").unwrap(), "ommd/0.12.0");
    assert_eq!(headers.get("x-team").unwrap(), "v");
}
