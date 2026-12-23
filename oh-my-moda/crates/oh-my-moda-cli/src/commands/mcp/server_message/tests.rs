use super::{
    format_server_message, render_health, sanitize_terminal, truncate_message,
    SERVER_MESSAGE_MAX_CHARS,
};
use super::super::health::HealthStatus;

/// AC-122-04：ESC／CR 等控制字元顯示前必須被去除，不得執行終端控制序列。
#[test]
fn sanitize_terminal_removes_control_characters() {
    assert_eq!(sanitize_terminal("a\x1b[31mbad\r\nx\u{7F}"), "a[31mbadx");
    assert_eq!(sanitize_terminal("\u{0000}\u{001F}NUL 與 US"), "NUL 與 US");
    assert_eq!(sanitize_terminal("正常訊息：forbidden: bad token"), "正常訊息：forbidden: bad token");
    let s = sanitize_terminal("\x1b[2Jforbidden: bad token\r\n");
    assert!(!s.contains('\x1b'));
    assert!(!s.contains('\r'));
    assert!(!s.contains('\n'));
    assert!(s.contains("forbidden: bad token"));
}

/// D-091：C1 控制字元（U+009B 是 8-bit CSI）與 Tab 也要去除。
#[test]
fn sanitize_terminal_removes_c1_controls() {
    assert_eq!(sanitize_terminal("a\u{9b}2Jb\u{9d}0;t\u{9c}\u{80}\u{9f}\tc"), "a2Jb0;tc");
}

/// NFR-122-01：超過長度上限截斷並提示。
#[test]
fn truncate_message_over_limit_is_marked() {
    let long = "x".repeat(1500);
    let out = truncate_message(&long);
    assert!(
        out.chars().count() <= SERVER_MESSAGE_MAX_CHARS + 40,
        "實際長度：{}",
        out.chars().count()
    );
    assert!(out.contains("已截斷"));
    assert!(out.starts_with(&"x".repeat(SERVER_MESSAGE_MAX_CHARS)));
}

/// 長度未超上限則原樣回傳。
#[test]
fn truncate_message_under_limit_unchanged() {
    let s = "forbidden: bad token";
    assert_eq!(truncate_message(s), s);
}

/// format_server_message：先 sanitize 再截斷。
#[test]
fn format_server_message_strips_escape_sequence() {
    let out = format_server_message("\x1b[2Jforbidden: bad token\r");
    assert_eq!(out, "[2Jforbidden: bad token");
    assert!(!out.contains('\x1b'));
    assert!(!out.contains('\r'));
}

/// render_health：JSON-RPC 錯誤時 code 保留於健檢行，message 以 Server message 回傳。
#[test]
fn render_health_json_rpc_error() {
    let health = HealthStatus::JsonRpcError {
        code: -32000,
        message: "forbidden: bad token".to_string(),
    };
    let (mark, server_message) = render_health(&health);
    assert_eq!(mark, "不可達（JSON-RPC 錯誤 -32000）");
    assert_eq!(server_message.as_deref(), Some("forbidden: bad token"));
}

/// render_health：正常連線為空狀態，不殘留舊訊息。
#[test]
fn render_health_ok_is_empty_state() {
    let (mark, server_message) = render_health(&HealthStatus::Ok);
    assert_eq!(mark, "可達");
    assert_eq!(server_message, None);
}

/// render_health：非 JSON-RPC 失敗不偽造 Server message。
#[test]
fn render_health_http_failure_no_server_message() {
    let (mark, server_message) = render_health(&HealthStatus::Unreachable("HTTP 401".to_string()));
    assert_eq!(mark, "不可達（HTTP 401）");
    assert_eq!(server_message, None);
}
