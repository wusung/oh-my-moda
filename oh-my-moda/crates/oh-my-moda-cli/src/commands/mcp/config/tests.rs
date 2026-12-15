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
