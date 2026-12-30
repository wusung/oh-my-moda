use super::*;

const SENTINEL: &str = "sentinel-7f3a";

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
        let err = ExtraHeaders::parse(name, SENTINEL).unwrap_err();
        assert_eq!(err.name, name, "{name} 應被拒絕");
        assert!(err.to_string().contains(name));
        // Debug 與 Display 不得印出標頭值
        assert!(!format!("{err:?}").contains(SENTINEL));
        assert!(!format!("{err}").contains(SENTINEL));
    }
}

#[test]
fn newline_in_name_or_value_is_rejected_without_leaking_value() {
    let err = ExtraHeaders::parse("X-Key", &format!("a\n{SENTINEL}")).unwrap_err();
    assert_eq!(err.name, "X-Key");
    assert!(err.to_string().contains("value"));
    assert!(!format!("{err:?}").contains(SENTINEL));
    assert!(!format!("{err}").contains(SENTINEL));

    let err = ExtraHeaders::parse("X\nKey", SENTINEL).unwrap_err();
    assert_eq!(err.name, "X\nKey");
    assert!(!format!("{err:?}").contains(SENTINEL));

    let err = ExtraHeaders::parse("X-Key", &format!("a\r\n{SENTINEL}")).unwrap_err();
    assert_eq!(err.name, "X-Key");
    assert!(!format!("{err:?}").contains(SENTINEL));
    assert!(!format!("{err}").contains(SENTINEL));
}

#[test]
fn invalid_name_and_value_are_rejected() {
    let err = ExtraHeaders::parse("Bad Name", SENTINEL).unwrap_err();
    assert_eq!(err.name, "Bad Name");
    assert_eq!(err.reason, "invalid header name");
    assert!(!format!("{err:?}").contains(SENTINEL));

    let err = ExtraHeaders::parse("", SENTINEL).unwrap_err();
    assert_eq!(err.name, "");
    assert_eq!(err.reason, "invalid header name");

    let err = ExtraHeaders::parse("X-Key", &format!("a\u{7f}{SENTINEL}")).unwrap_err();
    assert_eq!(err.name, "X-Key");
    assert_eq!(err.reason, "invalid header value");
    assert!(!format!("{err:?}").contains(SENTINEL));
    assert!(!format!("{err}").contains(SENTINEL));
}

#[test]
fn valid_header_is_stored_lowercase() {
    let h = ExtraHeaders::parse("X-Team", SENTINEL).unwrap();
    assert_eq!(h.inner, vec![("x-team".into(), SENTINEL.to_string())]);
    // Debug 只列名稱，不列值
    let debug = format!("{h:?}");
    assert!(debug.contains("x-team"));
    assert!(!debug.contains(SENTINEL));
}

#[test]
fn duplicate_name_replaces_value_case_insensitive() {
    let mut h = ExtraHeaders::new();
    h.insert("X-One", "1").unwrap();
    h.insert("x-one", "2").unwrap();
    h.insert("X-ONE", "3").unwrap();
    assert_eq!(h.inner, vec![("x-one".into(), "3".into())]);

    // X_ONE 與 x-one 是不同名稱（底線與連字不同），是獨立的一筆。
    h.insert("X_ONE", "4").unwrap();
    assert_eq!(h.inner.len(), 2);
    assert!(h.inner.contains(&("x-one".into(), "3".into())));
    assert!(h.inner.contains(&("x_one".into(), "4".into())));
}

#[test]
fn apply_adds_user_agent_and_headers() {
    let h = ExtraHeaders::parse("X-Team", SENTINEL).unwrap();
    let client = reqwest::Client::new();
    let request = client.get("http://example.com/chat/completions");
    let request = h.apply(request, "0.12.0");
    let built = request.build().unwrap();
    let headers = built.headers();
    assert_eq!(headers.get("user-agent").unwrap(), "ommd/0.12.0");
    assert_eq!(headers.get("x-team").unwrap(), SENTINEL);
}
