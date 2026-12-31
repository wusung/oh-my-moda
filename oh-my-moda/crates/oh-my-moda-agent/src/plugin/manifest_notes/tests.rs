//! SA-148 / REQ-139：`plugin.json` 格式錯誤但被忽略的說明性欄位。

use super::ignored_fields;
use serde_json::json;
use std::fs;
use std::path::Path;

fn base() -> serde_json::Value {
    json!({
        "name": "p",
        "$schema": "https://example.com/schema",
        "author": {"name": "x"},
        "description": "d",
        "displayName": "D",
        "homepage": "https://example.com",
        "keywords": ["k"],
        "license": "MIT",
        "repository": "https://github.com/x/p",
        "version": "1.0.0",
    })
}

fn write_manifest(root: &Path, file: &str, value: serde_json::Value) {
    let p = root.join(file);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, serde_json::to_string(&value).unwrap()).unwrap();
}

#[test]
fn author_is_number_reports_one() {
    let dir = tempfile::tempdir().unwrap();
    let mut m = base();
    m["author"] = json!(5);
    write_manifest(dir.path(), ".claude-plugin/plugin.json", m);
    let found = ignored_fields(dir.path());
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].reason.starts_with("author："), "{}", found[0].reason);
    assert!(found[0].file.ends_with(".claude-plugin/plugin.json"), "{}", found[0].file.display());
}

#[test]
fn author_and_homepage_bad_reports_two_in_order() {
    let dir = tempfile::tempdir().unwrap();
    let mut m = base();
    m["author"] = json!(5);
    m["homepage"] = json!("not a url");
    write_manifest(dir.path(), ".claude-plugin/plugin.json", m);
    let found = ignored_fields(dir.path());
    assert_eq!(found.len(), 2, "{found:?}");
    assert!(found[0].reason.starts_with("author："), "{}", found[0].reason);
    assert!(found[1].reason.starts_with("homepage："), "{}", found[1].reason);
}

#[test]
fn all_valid_reports_none() {
    let dir = tempfile::tempdir().unwrap();
    write_manifest(dir.path(), ".claude-plugin/plugin.json", base());
    let found = ignored_fields(dir.path());
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn skills_type_error_and_unknown_field_reports_none() {
    let dir = tempfile::tempdir().unwrap();
    let mut m = base();
    m["skills"] = json!(5);
    m["no_such_field"] = json!(1);
    write_manifest(dir.path(), "plugin.json", m);
    let found = ignored_fields(dir.path());
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn invalid_json_and_missing_file_reports_none() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("plugin.json"), "{not json").unwrap();
    let found = ignored_fields(dir.path());
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn secret_value_not_leaked_into_reason() {
    let dir = tempfile::tempdir().unwrap();
    let mut m = base();
    m["keywords"] = json!("SECRET-VALUE");
    write_manifest(dir.path(), ".claude-plugin/plugin.json", m);
    let found = ignored_fields(dir.path());
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(!found[0].reason.contains("SECRET-VALUE"), "{}", found[0].reason);
}
