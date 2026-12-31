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

/// D-087：add-json 傳輸字串與 Claude Code 對齊，type ws 對應 ws 傳輸；websocket/wss 作為
/// 型別名稱維持拒絕（D-053 既有裁決）。
#[test]
fn add_json_resolve_transport_ws_accepted() {
    assert_eq!(super::resolve_transport("ws1", "ws").unwrap(), "ws");
    assert_eq!(super::resolve_transport("ws1", "WS").unwrap(), "ws");
}

#[test]
fn add_json_resolve_transport_websocket_rejected() {
    let err = super::resolve_transport("ws1", "websocket").unwrap_err().to_string();
    assert!(err.contains("ws1"), "{err}");
    assert!(err.contains(r#"unknown "type""#), "{err}");
    assert!(err.contains(r#""ws""#), "{err}");
}

#[test]
fn add_json_resolve_transport_streamable_http_is_http() {
    assert_eq!(super::resolve_transport("s", "streamable-http").unwrap(), "http");
    assert_eq!(super::resolve_transport("s", "STREAMABLE-HTTP").unwrap(), "http");
}

/// AC-066-04(a)：未知 type 訊息含 `unknown "type"` 與伺服器名稱，並列出 ws。
#[test]
fn add_json_resolve_transport_unknown_rejected() {
    let err = super::resolve_transport("bad", "foo").unwrap_err().to_string();
    assert!(err.contains("bad"), "{err}");
    assert!(err.contains(r#"unknown "type""#), "{err}");
    assert!(err.contains(r#""ws""#), "{err}");
}

/// AC-066-04(a)(b)：拒絕時結束失敗，且設定檔不寫入該伺服器。
#[test]
fn add_json_rejected_type_does_not_write_config() {
    let tmp = tempfile::TempDir::new().expect("建立臨時目錄失敗");
    let cwd = super::super::tests::CwdGuard::enter(tmp.path());
    let bad = run(
        "bad".to_string(),
        r#"{"type":"foo","url":"https://example.invalid/mcp"}"#.to_string(),
        "project".to_string(),
        None,
    );
    drop(cwd);
    assert!(bad.is_err());
    let cfg = super::super::config::load_config(&tmp.path().join(".mcp.json"))
        .expect("讀取設定檔失敗");
    assert!(!cfg.contains_key("bad"));
}

/// D-087：type ws 的 add-json 成功寫入設定檔，transport 為 ws。
#[test]
fn add_json_ws_writes_config() {
    let tmp = tempfile::TempDir::new().expect("建立臨時目錄失敗");
    let cwd = super::super::tests::CwdGuard::enter(tmp.path());
    let result = run(
        "ws1".to_string(),
        r#"{"type":"ws","url":"ws://example.invalid/mcp"}"#.to_string(),
        "project".to_string(),
        None,
    );
    drop(cwd);
    assert!(result.is_ok(), "{result:?}");
    let cfg = super::super::config::load_config(&tmp.path().join(".mcp.json"))
        .expect("讀取設定檔失敗");
    let server = cfg.get("ws1").expect("ws1 伺服器應已寫入設定檔");
    assert_eq!(server.transport, "ws");
    assert_eq!(server.url.as_deref(), Some("ws://example.invalid/mcp"));
}

/// D-210：只有 `url`、沒有 `type`（或 `type` 空白）且沒有 `command` 時拒絕，結束碼 1、不寫入設定。
#[test]
fn add_json_url_without_type_rejected() {
    let tmp = tempfile::TempDir::new().expect("建立臨時目錄失敗");
    let cwd = super::super::tests::CwdGuard::enter(tmp.path());
    let result = run(
        "n1".to_string(),
        r#"{"url":"https://example.invalid/mcp"}"#.to_string(),
        "project".to_string(),
        None,
    );
    drop(cwd);
    let err = result.unwrap_err().to_string();
    assert!(err.contains(r#"it has a "url" but no "type""#), "{err}");
    assert!(err.contains("n1"), "{err}");
    let cfg = super::super::config::load_config(&tmp.path().join(".mcp.json"))
        .expect("讀取設定檔失敗");
    assert!(!cfg.contains_key("n1"), "設定不應寫入 n1：{cfg:?}");
}

/// D-210：`type` 為空白字串、有 `url`、沒有 `command` 時也拒絕。
#[test]
fn add_json_empty_type_with_url_rejected() {
    let tmp = tempfile::TempDir::new().expect("建立臨時目錄失敗");
    let cwd = super::super::tests::CwdGuard::enter(tmp.path());
    let result = run(
        "n2".to_string(),
        r#"{"type":"","url":"https://example.invalid/mcp"}"#.to_string(),
        "project".to_string(),
        None,
    );
    drop(cwd);
    let err = result.unwrap_err().to_string();
    assert!(err.contains(r#"it has a "url" but no "type""#), "{err}");
    let cfg = super::super::config::load_config(&tmp.path().join(".mcp.json"))
        .expect("讀取設定檔失敗");
    assert!(!cfg.contains_key("n2"));
}

/// D-210 對照：`type` 為 http／sse／ws 加 `url` 照常註冊，寫入的 type 正確。
#[test]
fn add_json_http_sse_ws_with_url_accepted() {
    for (kind, want) in [
        ("http", "http"),
        ("sse", "sse"),
        ("ws", "ws"),
    ] {
        let tmp = tempfile::TempDir::new().expect("建立臨時目錄失敗");
        let cwd = super::super::tests::CwdGuard::enter(tmp.path());
        let name = format!("s-{kind}");
        let result = run(
            name.clone(),
            format!(r#"{{"type":"{kind}","url":"https://example.invalid/mcp"}}"#),
            "project".to_string(),
            None,
        );
        drop(cwd);
        assert!(result.is_ok(), "{kind}: {result:?}");
        let cfg = super::super::config::load_config(&tmp.path().join(".mcp.json"))
            .expect("讀取設定檔失敗");
        let server = cfg.get(&name).unwrap_or_else(|| panic!("{kind} 應已寫入設定檔"));
        assert_eq!(server.transport, want, "{kind}");
        assert_eq!(server.url.as_deref(), Some("https://example.invalid/mcp"), "{kind}");
    }
}

/// D-210 對照：只有 `command` 照常註冊為 stdio（AC-066-04）。
#[test]
fn add_json_command_only_accepted() {
    let tmp = tempfile::TempDir::new().expect("建立臨時目錄失敗");
    let cwd = super::super::tests::CwdGuard::enter(tmp.path());
    let result = run(
        "c1".to_string(),
        r#"{"command":"true"}"#.to_string(),
        "project".to_string(),
        None,
    );
    drop(cwd);
    assert!(result.is_ok(), "{result:?}");
    let cfg = super::super::config::load_config(&tmp.path().join(".mcp.json"))
        .expect("讀取設定檔失敗");
    let server = cfg.get("c1").expect("c1 應已寫入設定檔");
    assert_eq!(server.transport, "stdio");
    assert_eq!(server.command, Some("true".to_string()));
}

/// D-210 對照：`command` 與 `url` 都有而沒有 `type`，維持 D-207 為 stdio。
#[test]
fn add_json_command_and_url_without_type_accepted() {
    let tmp = tempfile::TempDir::new().expect("建立臨時目錄失敗");
    let cwd = super::super::tests::CwdGuard::enter(tmp.path());
    let result = run(
        "c2".to_string(),
        r#"{"command":"true","url":"https://example.invalid/mcp"}"#.to_string(),
        "project".to_string(),
        None,
    );
    drop(cwd);
    assert!(result.is_ok(), "{result:?}");
    let cfg = super::super::config::load_config(&tmp.path().join(".mcp.json"))
        .expect("讀取設定檔失敗");
    let server = cfg.get("c2").expect("c2 應已寫入設定檔");
    assert_eq!(server.transport, "stdio");
    assert_eq!(server.command, Some("true".to_string()));
    assert_eq!(server.url.as_deref(), Some("https://example.invalid/mcp"));
}
