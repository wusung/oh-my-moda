//! REQ-092 FR-092-04：`sessionRecap` 開關的解析與 settings 讀寫。

use super::*;

#[test]
fn missing_key_means_no_value() {
    let dir = tempfile::tempdir().unwrap();
    let f = dir.path().join("settings.json");
    std::fs::write(&f, r#"{"model":"x"}"#).unwrap();
    assert_eq!(read_value(&[f]), None);
}

#[test]
fn first_bool_layer_wins_and_non_bool_is_skipped() {
    let dir = tempfile::tempdir().unwrap();
    let a = dir.path().join("a.json");
    let b = dir.path().join("b.json");
    let c = dir.path().join("c.json");
    std::fs::write(&a, r#"{"sessionRecap":"no"}"#).unwrap();
    std::fs::write(&b, r#"{"sessionRecap":false}"#).unwrap();
    std::fs::write(&c, r#"{"sessionRecap":true}"#).unwrap();
    assert_eq!(read_value(&[a, b.clone(), c]), Some((false, b)));
}

#[test]
fn persist_keeps_other_keys_and_round_trips() {
    let dir = tempfile::tempdir().unwrap();
    let f = dir.path().join("sub").join("settings.json");
    persist(&f, false).unwrap();
    assert_eq!(read_value(&[f.clone()]), Some((false, f.clone())));
    std::fs::write(&f, r#"{"model":"m","sessionRecap":false}"#).unwrap();
    persist(&f, true).unwrap();
    let json: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&f).unwrap()).unwrap();
    assert_eq!(json["model"], "m");
    assert_eq!(json[KEY], true);
}

#[test]
fn write_path_prefers_layer_that_sets_key() {
    let dir = tempfile::tempdir().unwrap();
    let a = dir.path().join("a.json");
    let b = dir.path().join("b.json");
    std::fs::write(&a, "{}").unwrap();
    std::fs::write(&b, r#"{"sessionRecap":true}"#).unwrap();
    assert_eq!(write_path(&[a, b.clone()]), b);
}

#[test]
fn parse_toggle_accepts_common_words() {
    assert_eq!(parse_toggle("on"), Some(true));
    assert_eq!(parse_toggle("OFF"), Some(false));
    assert_eq!(parse_toggle("true"), Some(true));
    assert_eq!(parse_toggle("disable"), Some(false));
    assert_eq!(parse_toggle("maybe"), None);
}
