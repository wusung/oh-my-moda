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
    assert_eq!(parse_transport("stdio").unwrap(), "stdio");
    assert_eq!(parse_transport("SSE").unwrap(), "sse");
    assert_eq!(parse_transport("HTTP").unwrap(), "http");
    // `mcp add` 不接受 WebSocket，與 Claude Code 相同；`add-json` 接受（D-087）。
    assert!(parse_transport("ws").is_err());
    assert!(parse_transport("websocket").is_err());
    assert!(parse_transport("bogus").is_err());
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

/// D-053：讀取 `type` 優先、沒有才讀舊 `transport`（寫入格式見 tests/d053、d079）。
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
}

#[cfg(unix)]
#[test]
fn an_existing_config_is_written_in_place() {
    use std::os::unix::fs::MetadataExt;
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join(".mcp.json");
    std::fs::write(&path, r#"{"mcpServers":{"gone":{"command":"a-long-command-name"}},"other":1}"#).unwrap();
    let inode = std::fs::metadata(&path).unwrap().ino();
    assert!(remove_entry(Scope::Project, tmp.path(), "gone").unwrap());
    assert_eq!(std::fs::metadata(&path).unwrap().ino(), inode);
    let root: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(root, serde_json::json!({"mcpServers": {}, "other": 1}));
}
