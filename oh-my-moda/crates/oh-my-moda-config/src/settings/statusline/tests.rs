use super::*;
use std::fs;
use std::path::PathBuf;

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

#[test]
fn write_status_line_creates_section_and_script() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("settings.json");
    assert!(write_status_line(&path, "hello context").is_ok());
    let root = read_settings_object(&path).unwrap();
    let sl = root.get("statusLine").expect("statusLine present");
    assert_eq!(sl.get("type").and_then(|v| v.as_str()), Some("command"));
    assert_eq!(
        sl.get("command").and_then(|v| v.as_str()).unwrap(),
        statusline_script_path(&path).to_str().unwrap()
    );
    let script = statusline_script_path(&path);
    assert!(script.exists());
    let content = fs::read_to_string(&script).unwrap();
    assert!(content.contains("hello context"));
    assert!(content.starts_with("#!/bin/sh"));
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = fs::metadata(&script).unwrap().permissions();
        assert_eq!(mode.mode() & 0o777, 0o755);
    }
}

#[test]
fn write_status_line_round_trip_preserves_other_keys() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("settings.json");
    fs::write(&path, r#"{"model":{"name":"x"},"other":1}"#).unwrap();
    assert!(write_status_line(&path, "ctx").is_ok());
    let root = read_settings_object(&path).unwrap();
    assert_eq!(root.get("other").and_then(|v| v.as_i64()), Some(1));
    assert_eq!(
        root.get("model")
            .and_then(|v| v.get("name"))
            .and_then(|v| v.as_str()),
        Some("x")
    );
    assert!(root.get("statusLine").is_some());
}

#[test]
fn remove_status_line_removes_section_and_script() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("settings.json");
    assert!(write_status_line(&path, "ctx").is_ok());
    let script = statusline_script_path(&path);
    assert!(script.exists());
    assert!(remove_status_line(&path).unwrap());
    let root = read_settings_object(&path).unwrap();
    assert!(root.get("statusLine").is_none());
    assert!(!script.exists());
    assert!(!remove_status_line(&path).unwrap());
}

#[test]
fn remove_status_line_missing_file_is_noop() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("settings.json");
    assert!(!remove_status_line(&path).unwrap());
}

#[test]
fn statusline_script_path_is_next_to_settings() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("settings.json");
    assert_eq!(statusline_script_path(&path), path.with_file_name("statusline.sh"));
}
