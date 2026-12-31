//! 單元測試：`render` 的排版（欄位對齊、省略列、控制字元移除）。

use super::*;

fn base_status() -> Status {
    Status {
        version: "0.12.0 (oh my jet)".to_string(),
        session_name: Some("my-session".to_string()),
        session_id: "1e0f64b7-1765-4f62-8874-7cd5c5f3d71f".to_string(),
        directory: "/home/me/project".to_string(),
        session_kind: "interactive".to_string(),
        model: "glm-5".to_string(),
        provider: "moda (https://example.com)".to_string(),
        account: "env:OMMD_API_KEY".to_string(),
        connection: "OK".to_string(),
    }
}

#[test]
fn render_aligns_fields() {
    let lines = render(&base_status());
    assert_eq!(
        lines,
        vec![
            "Version:       0.12.0 (oh my jet)",
            "Session name:  my-session",
            "Session ID:    1e0f64b7-1765-4f62-8874-7cd5c5f3d71f",
            "Directory:     /home/me/project",
            "Session kind:  interactive",
            "Model:         glm-5",
            "Provider:      moda (https://example.com)",
            "Account:       env:OMMD_API_KEY",
            "Connection:    OK",
        ]
    );
}

#[test]
fn render_omits_session_name_when_none() {
    let mut s = base_status();
    s.session_name = None;
    let lines = render(&s);
    assert!(!lines.iter().any(|l| l.starts_with("Session name:")));
    assert_eq!(lines[0], "Version:       0.12.0 (oh my jet)");
    assert_eq!(lines[1], "Session ID:    1e0f64b7-1765-4f62-8874-7cd5c5f3d71f");
    assert_eq!(lines.last(), Some(&"Connection:    OK".to_string()));
}

#[test]
fn render_strips_terminal_control_chars() {
    let mut s = base_status();
    s.session_name = Some("\x1b[1;31mred\x1b[0m".to_string());
    s.account = "\x1b[2Kevil".to_string();
    let lines = render(&s);
    assert!(lines.iter().any(|l| l == "Session name:  red"));
    assert!(lines.iter().any(|l| l == "Account:       evil"));
    assert!(!lines.iter().any(|l| l.contains('\u{1b}')));
}
