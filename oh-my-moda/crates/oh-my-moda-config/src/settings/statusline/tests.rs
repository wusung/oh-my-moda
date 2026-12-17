use super::*;

#[test]
fn status_line_defaults_are_empty_and_disabled() {
    let s = StatusLineSettings::default();
    assert_eq!(s.r#type, "");
    assert_eq!(s.command, "");
    assert_eq!(s.padding, 0);
    assert_eq!(s.refresh_interval, 0);
    assert!(!s.hide_vim_mode_indicator);
    assert_eq!(s.effective_refresh_interval(), 1);
}

#[test]
fn status_line_parses_full_json() {
    let json = r#"{"type":"command","command":"echo hi","padding":2,"refreshInterval":5,"hideVimModeIndicator":true}"#;
    let s: StatusLineSettings = serde_json::from_str(json).unwrap();
    assert_eq!(s.r#type, "command");
    assert_eq!(s.command, "echo hi");
    assert_eq!(s.padding, 2);
    assert_eq!(s.refresh_interval, 5);
    assert!(s.hide_vim_mode_indicator);
    assert_eq!(s.effective_refresh_interval(), 5);
}

#[test]
fn status_line_refresh_interval_floors_at_one() {
    let s: StatusLineSettings = serde_json::from_str(r#"{"refreshInterval":0}"#).unwrap();
    assert_eq!(s.effective_refresh_interval(), 1);
    let s: StatusLineSettings = serde_json::from_str(r#"{}"#).unwrap();
    assert_eq!(s.effective_refresh_interval(), 1);
}
