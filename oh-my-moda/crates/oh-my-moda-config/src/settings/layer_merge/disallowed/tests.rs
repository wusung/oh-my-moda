//! D-239：`disallowedTools` 各層合併（managed 與檔案層聯集，managed 空陣列不清除下層）。
use crate::settings::{merge_and_validate, FallbackParse, Settings};
use super::*;
use serde_json::{json, Value};
use std::path::PathBuf;

fn layer(name: &str, v: Value) -> (String, PathBuf, Settings, FallbackParse) {
    let path = PathBuf::from(format!("{name}.json"));
    let parsed = Settings::from_obj(v.as_object().unwrap().clone(), &path, name);
    (name.to_string(), path, parsed.settings, parsed.fallback)
}

fn strings(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

#[test]
fn union_keeps_base_order_and_dedupes() {
    let mut base = strings(&["webfetch", "bash"]);
    union_into(&mut base, &strings(&["write", "bash"]));
    assert_eq!(base, strings(&["webfetch", "bash", "write"]));
}

#[test]
fn merge_disallowed_unions_managed_and_file() {
    let m = strings(&["write"]);
    let f = strings(&["webfetch"]);
    assert_eq!(merge_disallowed(Some(&m), Some(&f)), Some(strings(&["webfetch", "write"])));
}

#[test]
fn merge_disallowed_empty_managed_keeps_file() {
    let m: Vec<String> = Vec::new();
    let f = strings(&["webfetch"]);
    assert_eq!(merge_disallowed(Some(&m), Some(&f)), Some(strings(&["webfetch"])));
}

#[test]
fn merge_disallowed_none_when_unset() {
    assert_eq!(merge_disallowed(None, None), None);
}

#[test]
fn merged_settings_disable_tools_from_both_managed_and_user() {
    // 使用者禁用 webfetch、managed 禁用 write：兩者都必須禁用（D-239 的缺陷情境）。
    let managed = layer("managed", json!({"disallowedTools": ["write"]}));
    let file = layer("project", json!({"disallowedTools": ["webfetch"]}));
    let s = merge_and_validate(Some(managed), Some(file)).0;
    assert_eq!(s.disallowed_tools, Some(strings(&["webfetch", "write"])));
}

#[test]
fn merged_settings_managed_empty_array_keeps_file_disable() {
    let managed = layer("managed", json!({"disallowedTools": []}));
    let file = layer("project", json!({"disallowedTools": ["webfetch"]}));
    let s = merge_and_validate(Some(managed), Some(file)).0;
    assert_eq!(s.disallowed_tools, Some(strings(&["webfetch"])));
}
