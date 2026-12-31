//! D-241：managed 的 `skills`、`context`、`checkpoint` 逐鍵合併，保留下層其他鍵。
//!
//! 建法照 `layer_merge/managed_tests.rs`：從 JSON 解析而來，`layer_keys` 才有值。

use crate::settings::{merge_and_validate, Settings};
use super::super::FileLayer;
use serde_json::{json, Value};
use std::path::PathBuf;

fn layer(name: &str, v: Value) -> FileLayer {
    let path = PathBuf::from(format!("{name}.json"));
    let parsed = Settings::from_obj(v.as_object().unwrap().clone(), &path);
    (name.to_string(), path, parsed.settings, parsed.fallback)
}

fn merged(managed: Value, file: Value) -> Settings {
    merge_and_validate(Some(layer("managed", managed)), Some(layer("project", file))).0
}

/// 三個區段各一項：managed 只寫一個鍵，下層其他鍵保留，managed 的鍵生效。
#[test]
fn skills_only_writes_paths_keeps_file_auto_load() {
    let s = merged(
        json!({"skills": {"paths": ["/m"]}}),
        json!({"skills": {"paths": ["/f"], "auto_load": true}}),
    );
    assert_eq!(s.skills.paths, vec!["/f".to_string(), "/m".to_string()]);
    assert!(s.skills.auto_load); // 下層保留，managed 未寫 auto_load 不覆寫
}

#[test]
fn context_only_writes_autocompact_keeps_file_summary() {
    let s = merged(
        json!({"context": {"autocompact": "tokens:50000"}}),
        json!({"context": {"autocompact": "auto", "summary_length": 50}}),
    );
    assert_eq!(s.context.autocompact, "tokens:50000"); // managed 生效
    assert_eq!(s.context.summary_length, 50); // 下層其他鍵保留
}

#[test]
fn checkpoint_only_writes_enabled_keeps_file_max() {
    let s = merged(
        json!({"checkpoint": {"enabled": true}}),
        json!({"checkpoint": {"enabled": false, "max_checkpoints": 200}}),
    );
    assert!(s.checkpoint.enabled); // managed 生效
    assert_eq!(s.checkpoint.max_checkpoints, 200); // 下層其他鍵保留
}

/// managed 明確寫預設值會蓋過下層；對照：沒寫時保留下層的值。
#[test]
fn skills_explicit_auto_load_overrides_file() {
    let s = merged(
        json!({"skills": {"auto_load": true}}),
        json!({"skills": {"auto_load": false}}),
    );
    assert!(s.skills.auto_load);
}

#[test]
fn skills_absent_from_managed_keeps_file_auto_load() {
    let s = merged(
        json!({}), // managed 沒寫 skills
        json!({"skills": {"auto_load": false}}),
    );
    assert!(!s.skills.auto_load);
}

/// `skills.paths` 聯集、去重；managed 空陣列不清除下層。
#[test]
fn skills_paths_union_dedup() {
    let s = merged(
        json!({"skills": {"paths": ["/a", "/b"]}}),
        json!({"skills": {"paths": ["/b", "/c"]}}),
    );
    assert_eq!(s.skills.paths, vec!["/b".to_string(), "/c".to_string(), "/a".to_string()]);
}

#[test]
fn skills_empty_paths_does_not_clear_file() {
    let s = merged(
        json!({"skills": {"paths": []}}),
        json!({"skills": {"paths": ["/f"]}}),
    );
    assert_eq!(s.skills.paths, vec!["/f".to_string()]);
}

/// managed 的鍵是 `null` 時保留下層。
#[test]
fn skills_null_keeps_file() {
    let s = merged(
        json!({"skills": {"auto_load": null}}),
        json!({"skills": {"auto_load": false}}),
    );
    assert!(!s.skills.auto_load);
}

#[test]
fn context_null_keeps_file_summary_length() {
    let s = merged(
        json!({"context": {"summary_length": null}}),
        json!({"context": {"summary_length": 70}}),
    );
    assert_eq!(s.context.summary_length, 70);
}

#[test]
fn checkpoint_null_keeps_file_enabled() {
    let s = merged(
        json!({"checkpoint": {"enabled": null}}),
        json!({"checkpoint": {"enabled": true}}),
    );
    assert!(s.checkpoint.enabled);
}
