use super::*;
use std::env;
use std::fs;
use std::path::PathBuf;

static ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

// Set OMMD_SETTINGS_FILE to a temp settings file for the duration of `f`, then restore.
fn with_settings_file<F: FnOnce(&PathBuf)>(f: F) {
    let _guard = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("settings.json");
    let saved = env::var("OMMD_SETTINGS_FILE").ok();
    unsafe { env::set_var("OMMD_SETTINGS_FILE", path.to_str().unwrap()) };
    f(&path);
    match saved {
        Some(v) => unsafe { env::set_var("OMMD_SETTINGS_FILE", v) },
        None => unsafe { env::remove_var("OMMD_SETTINGS_FILE") },
    }
    let _ = dir;
}

#[test]
fn write_status_line_creates_section_and_script() {
    with_settings_file(|path| {
        assert!(write_status_line("hello context").is_ok());
        let root = read_json_object(path).unwrap();
        let sl = root.get("statusLine").expect("statusLine present");
        assert_eq!(sl.get("type").and_then(|v| v.as_str()), Some("command"));
        assert_eq!(
            sl.get("command").and_then(|v| v.as_str()).unwrap(),
            script_path_for(path).to_str().unwrap()
        );
        let script = script_path_for(path);
        assert!(script.exists());
        let content = fs::read_to_string(&script).unwrap();
        assert!(content.contains("hello context"));
        assert!(content.starts_with("#!/bin/sh"));
    });
}

#[test]
fn write_status_line_round_trip_preserves_other_keys() {
    with_settings_file(|path| {
        fs::write(path, r#"{"model":{"name":"x"},"other":1}"#).unwrap();
        assert!(write_status_line("ctx").is_ok());
        let root = read_json_object(path).unwrap();
        assert_eq!(root.get("other").and_then(|v| v.as_i64()), Some(1));
        assert!(root.get("statusLine").is_some());
    });
}

#[test]
fn remove_status_line_removes_section() {
    with_settings_file(|path| {
        assert!(write_status_line("ctx").is_ok());
        assert!(remove_status_line().unwrap());
        let root = read_json_object(path).unwrap();
        assert!(root.get("statusLine").is_none());
        assert!(!remove_status_line().unwrap());
    });
}

#[test]
fn script_path_is_next_to_settings() {
    with_settings_file(|path| {
        assert_eq!(script_path_for(path), path.with_file_name("statusline.sh"));
    });
}
