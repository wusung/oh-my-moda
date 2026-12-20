use super::*;

#[test]
fn scope_from_str_valid() {
    assert_eq!(Scope::from_str("local").unwrap(), Scope::Local);
    assert_eq!(Scope::from_str("user").unwrap(), Scope::User);
    assert_eq!(Scope::from_str("project").unwrap(), Scope::Project);
    assert!(Scope::from_str("bogus").is_err());
}

#[test]
fn parse_transport_stdio_sse_http() {
    assert_eq!(parse_transport("stdio", false).unwrap(), "stdio");
    assert_eq!(parse_transport("SSE", false).unwrap(), "sse");
    assert_eq!(parse_transport("HTTP", false).unwrap(), "http");
    assert!(parse_transport("websocket", false).is_err());
}

#[test]
fn parse_transport_websocket_allowed() {
    assert_eq!(parse_transport("websocket", true).unwrap(), "websocket");
}

#[test]
fn parse_env_and_header_kv() {
    assert_eq!(
        parse_env_kv("KEY=value").unwrap(),
        ("KEY".to_string(), "value".to_string())
    );
    assert!(parse_env_kv("NOEQUALS").is_err());
    assert_eq!(
        parse_header_kv("X-Token: abc").unwrap(),
        ("X-Token".to_string(), "abc".to_string())
    );
    assert!(parse_header_kv("NO_COLON").is_err());
}

/// D-053：讀取 `type` 優先、沒有才讀舊 `transport`；寫入只用 `type`。
#[test]
fn type_field_preferred_over_legacy_transport() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join(".mcp.json");
    fs::write(
        &path,
        r#"{"mcpServers":{"a":{"type":"http","url":"u"},"b":{"transport":"sse","url":"u"},"c":{"type":"http","transport":"sse","url":"u"}}}"#,
    )
    .unwrap();
    let servers = load_config(&path).unwrap();
    assert_eq!(servers["a"].transport, "http");
    assert_eq!(servers["b"].transport, "sse");
    assert_eq!(servers["c"].transport, "http");
    save_config(&path, &servers).unwrap();
    let raw = fs::read_to_string(&path).unwrap();
    assert!(raw.contains(r#""type": "sse""#) && !raw.contains("\"transport\""), "{raw}");
}
