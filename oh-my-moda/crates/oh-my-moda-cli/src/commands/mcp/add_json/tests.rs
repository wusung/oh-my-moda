use super::*;

/// AC-066-04：`add-json` JSON 未帶 `type` 時應預設 stdio（命令式伺服器），
/// 讓 `{"command":"true"}` 這類 stdio 風格定義成功註冊（與 claude mcp add-json 一致）。
#[test]
fn add_json_missing_type_defaults_to_stdio() {
    let tmp = tempfile::TempDir::new().expect("建立臨時目錄失敗");
    // 與 commands::mcp::tests 共用 TEST_CWD_MUTEX，序列化行程全域 env::current_dir() 的變更。
    let cwd = super::super::tests::CwdGuard::enter(tmp.path());
    let result = run(
        "piped".to_string(),
        r#"{"command":"true"}"#.to_string(),
        "project".to_string(),
        None,
    );
    drop(cwd);
    assert!(
        result.is_ok(),
        "缺 type 的 add-json 應預設 stdio 並成功註冊：{result:?}"
    );

    let cfg = super::super::config::load_config(&tmp.path().join(".mcp.json"))
        .expect("讀取設定檔失敗");
    let server = cfg.get("piped").expect("piped 伺服器應已寫入設定檔");
    assert_eq!(server.transport, "stdio");
    assert_eq!(server.command, Some("true".to_string()));
}

/// D-053 Redo（REQ-066）：add-json 傳輸字串與 Claude Code 對齊。
#[test]
fn add_json_resolve_transport_streamable_http_is_http() {
    assert_eq!(super::resolve_transport("s", "streamable-http").unwrap(), "http");
    assert_eq!(super::resolve_transport("s", "STREAMABLE-HTTP").unwrap(), "http");
}

/// AC-066-04(a)：訊息含 `unknown "type"` 與 `"ws"`，並指出伺服器名稱。
#[test]
fn add_json_resolve_transport_websocket_rejected() {
    let err = super::resolve_transport("bad", "websocket").unwrap_err().to_string();
    assert!(err.contains("bad"), "{err}");
    assert!(err.contains(r#"unknown "type""#), "{err}");
    assert!(err.contains(r#""ws""#), "{err}");
}

/// AC-066-04(b) 過渡期：訊息含伺服器名稱並說明不支援 WebSocket（ws）。
#[test]
fn add_json_resolve_transport_ws_rejected() {
    let err = super::resolve_transport("ws1", "ws").unwrap_err().to_string();
    assert!(err.contains("ws1"), "{err}");
    assert!(err.contains("尚未支援 WebSocket（ws）"), "{err}");
}

/// AC-066-04(a)(b)：拒絕時結束失敗，且設定檔不寫入該伺服器。
#[test]
fn add_json_rejected_type_does_not_write_config() {
    let tmp = tempfile::TempDir::new().expect("建立臨時目錄失敗");
    let cwd = super::super::tests::CwdGuard::enter(tmp.path());
    let bad = run(
        "bad".to_string(),
        r#"{"type":"websocket","url":"wss://example.invalid/mcp"}"#.to_string(),
        "project".to_string(),
        None,
    );
    let ws = run(
        "ws1".to_string(),
        r#"{"type":"ws","url":"wss://example.invalid/mcp"}"#.to_string(),
        "project".to_string(),
        None,
    );
    drop(cwd);
    assert!(bad.is_err() && ws.is_err());
    let cfg = super::super::config::load_config(&tmp.path().join(".mcp.json"))
        .expect("讀取設定檔失敗");
    assert!(!cfg.contains_key("bad") && !cfg.contains_key("ws1"));
}
