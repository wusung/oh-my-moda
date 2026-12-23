use super::*;
use serde_json::{Value, json};

fn vars(name: &str) -> Option<String> {
    match name {
        "TOKEN" => Some("MARK-token".to_string()),
        "CRLF" => Some("a\r\nX-Evil: 1\0b".to_string()),
        "BAD" => Some("a\u{7}b".to_string()),
        "UNSET" => None,
        _ => Some(format!("MARK-{name}")),
    }
}

fn build_from(headers: Value, allowed: &[&str], limit: Option<&[&str]>) -> Result<HeaderMap, String> {
    let fields: HttpHookFields = serde_json::from_value(json!({"headers": headers, "allowedEnvVars": allowed})).unwrap();
    let limits = HttpHookLimits { urls: None, env_vars: limit.map(|l| l.iter().map(|s| s.to_string()).collect()) };
    build(&Url::parse("http://127.0.0.1/").unwrap(), &fields, &limits, vars).map(|(map, _)| map)
}

fn value(template: &str, allowed: &[&str], limit: Option<&[&str]>) -> String {
    let map = build_from(json!({"X-T": template}), allowed, limit).unwrap();
    map["x-t"].to_str().unwrap().to_string()
}

#[test]
fn expands_only_when_both_lists_allow() {
    for (template, allowed, limit, want) in [
        ("Bearer $TOKEN", &["TOKEN"][..], None, "Bearer MARK-token"),
        ("${TOKEN}x", &["TOKEN"], None, "MARK-tokenx"),
        ("$TOKENx", &["TOKEN"], None, ""), // 變數名稱是 TOKENx
        ("a$TOKEN", &[], None, "a"),
        ("a$TOKEN", &["token"], None, "a"),
        ("a$TOKEN", &["TOKEN"], Some(&["OTHER"][..]), "a"),
        ("a$TOKEN", &["TOKEN"], Some(&[]), "a"),
        ("a$TOKEN", &["TOKEN"], Some(&["TOKEN"]), "aMARK-token"),
        ("a$TOKEN", &[], Some(&["TOKEN"]), "a"),
        ("a${UNSET}b", &["UNSET"], None, "ab"),
        ("$5 ${ ${TOKEN $", &["TOKEN"], None, "$5 ${ ${TOKEN $"),
        ("$CRLF", &["CRLF"], None, "aX-Evil: 1b"),
        ("a\r\nX-Evil: 1", &[], None, "aX-Evil: 1"),
    ] {
        assert_eq!(value(template, allowed, limit), want, "{template} {allowed:?} {limit:?}");
    }
}

/// FR-305-07：憑證變數一律為空，大小寫不同的寫法也一樣。
#[test]
fn credentials_are_empty_even_when_listed() {
    for name in SENSITIVE_ENV_VARS {
        for name in [name.to_string(), name.to_lowercase()] {
            assert_eq!(value(&format!("a${{{name}}}"), &[&name], Some(&[&name])), "a", "{name}");
        }
    }
}

#[test]
fn connection_headers_cannot_be_overridden() {
    let map = build_from(
        json!({"Host": "evil", "content-length": "1", "Transfer-Encoding": "chunked", "CONNECTION": "x",
            "Accept-Encoding": "gzip", "content-type": "application/x", "X-Ok": "1"}),
        &[],
        None,
    )
    .unwrap();
    for name in ["host", "content-length", "transfer-encoding", "connection", "accept-encoding"] {
        assert!(!map.contains_key(name), "{name}");
    }
    assert_eq!((&map["content-type"], &map["x-ok"]), (&HeaderValue::from_static("application/x"), &HeaderValue::from_static("1")));
}

#[test]
fn invalid_headers_fail_with_the_name_only() {
    let error = build_from(json!({"X-T": "MARK$BAD"}), &["BAD"], None).unwrap_err();
    assert_eq!(error, "invalid value for header \"X-T\"");
    for name in ["", "a b", "a:b", "a\r\nb"] {
        let error = build_from(json!({name: "MARK"}), &[], None).unwrap_err();
        assert!(error.starts_with("invalid header name") && !error.contains("MARK"), "{error}");
    }
}

#[test]
fn defaults_and_url_credentials() {
    let map = build_from(json!({}), &[], None).unwrap();
    assert_eq!(map["content-type"], "application/json");
    assert!(map["user-agent"].to_str().unwrap().starts_with("ommd/"));
    assert_eq!(map.len(), 2);

    let url = Url::parse("http://user:pw@127.0.0.1/").unwrap();
    let auth = |headers: Value| {
        let fields: HttpHookFields = serde_json::from_value(json!({"headers": headers})).unwrap();
        build(&url, &fields, &HttpHookLimits::default(), vars).unwrap().0["authorization"].clone()
    };
    assert_eq!(auth(json!({})), "Basic dXNlcjpwdw=="); // base64("user:pw")
    assert_eq!(auth(json!({"authorization": "mine"})), "mine");
}
