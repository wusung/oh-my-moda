use super::*;
use std::env;

#[test]
fn load_reads_only_managed_claude_md() {
    let dir = tempfile::tempdir().unwrap();
    let managed = dir.path().join("managed.json");
    std::fs::write(&managed, r##"{"claudeMd": "# Hello managed"}"##).unwrap();
    unsafe { env::set_var("OMMD_MANAGED_SETTINGS_FILE", &managed) };
    let got = load();
    assert!(got.is_some());
    let (path, text) = got.unwrap();
    assert_eq!(path, managed);
    assert_eq!(text, "# Hello managed");
}

#[test]
fn non_string_or_blank_claude_md_returns_none() {
    let dir = tempfile::tempdir().unwrap();
    let managed = dir.path().join("managed.json");
    for content in [
        r#"{"claudeMd": 5}"#,
        r#"{"claudeMd": ["a"]}"#,
        r#"{"claudeMd": "   "}"#,
        r#"{}"#,
    ] {
        std::fs::write(&managed, content).unwrap();
        unsafe { env::set_var("OMMD_MANAGED_SETTINGS_FILE", &managed) };
        assert_eq!(load(), None, "{content}");
    }
}
