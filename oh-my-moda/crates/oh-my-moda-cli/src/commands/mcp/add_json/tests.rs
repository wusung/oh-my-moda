use super::*;
use std::env;
use std::sync::Mutex;

/// AC-066-04：`add-json` JSON 未帶 `type` 時應預設 stdio（命令式伺服器），
/// 讓 `{"command":"true"}` 這類 stdio 風格定義成功註冊（與 claude mcp add-json 一致）。
#[test]
fn add_json_missing_type_defaults_to_stdio() {
    let tmp = tempfile::TempDir::new().expect("建立臨時目錄失敗");
    let prev = env::current_dir().expect("讀取目前目錄失敗");
    // 與 commands::mcp::tests 共用 TEST_CWD_MUTEX，序列化行程全域 env::current_dir() 的變更。
    let _guard: std::sync::MutexGuard<'_, ()> = super::super::TEST_CWD_MUTEX.lock().unwrap();
    let _ = env::set_current_dir(tmp.path());
    let result = run(
        "piped".to_string(),
        r#"{"command":"true"}"#.to_string(),
        "project".to_string(),
        None,
    );
    let _ = env::set_current_dir(&prev);
    drop(_guard);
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
    assert_eq!(super::resolve_transport("streamable-http").unwrap(), "http");
    assert_eq!(super::resolve_transport("STREAMABLE-HTTP").unwrap(), "http");
}

#[test]
fn add_json_resolve_transport_websocket_rejected() {
    let err = super::resolve_transport("websocket").unwrap_err().to_string();
    assert!(err.contains("expected one of stdio, sse, http, ws"));
    assert!(err.contains("'websocket'"));
}

#[test]
fn add_json_resolve_transport_ws_rejected() {
    let err = super::resolve_transport("ws").unwrap_err().to_string();
    assert!(err.contains("尚未支援 WebSocket 傳輸（D-087）"));
}
