use super::super::health::HealthStatus;
use super::render_health;

/// AC-122-01：單一伺服器頁面顯示含 message 的 Server message 列。
#[test]
fn render_health_json_rpc_error_shows_server_message() {
    let health = HealthStatus::JsonRpcError {
        code: -32000,
        message: "forbidden: bad token".to_string(),
    };
    let (mark, server_message) = render_health(&health);
    assert!(mark.contains("JSON-RPC 錯誤 -32000"), "實際：{mark}");
    assert_eq!(server_message.as_deref(), Some("forbidden: bad token"));
}

/// AC-122-02：正常連線後 Server message 為空狀態。
#[test]
fn render_health_ok_is_empty_state() {
    let (mark, server_message) = render_health(&HealthStatus::Ok);
    assert_eq!(mark, "可達");
    assert_eq!(server_message, None);
}

/// AC-122-03：非 JSON-RPC 失敗不顯示偽造訊息。
#[test]
fn render_health_http_failure_no_server_message() {
    let (mark, server_message) = render_health(&HealthStatus::Unreachable("HTTP 401".to_string()));
    assert_eq!(mark, "不可達（HTTP 401）");
    assert_eq!(server_message, None);
}

/// AC-122-04：控制字元不殘留於顯示內容。
#[test]
fn render_health_strips_control_characters_from_message() {
    let health = HealthStatus::JsonRpcError {
        code: -32000,
        message: "\x1b[2Jforbidden: bad token\r\n".to_string(),
    };
    let (_mark, server_message) = render_health(&health);
    let shown = server_message.as_deref().expect("應有 Server message");
    assert!(shown.contains("forbidden: bad token"));
    assert!(!shown.contains('\x1b'));
    assert!(!shown.contains('\r'));
    assert!(!shown.contains('\n'));
}
