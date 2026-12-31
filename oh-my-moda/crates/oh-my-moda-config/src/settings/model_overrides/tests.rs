use super::*;
use serde_json::json;
use std::path::Path;

fn object(value: Value) -> Map<String, Value> {
    value.as_object().unwrap().clone()
}

/// AC-177-07、08：無效的條目各有一個原因，其他條目保留；不是物件時整個不採用。
#[test]
fn invalid_entries_are_dropped_one_by_one() {
    let mut obj = object(json!({"modelOverrides": {"a.1": "x", "b": 123, "c": "", "": "y"}}));
    let problems = drop_invalid(&mut obj);
    assert_eq!(obj["modelOverrides"], json!({"a.1": "x"}));
    assert_eq!(problems.len(), 3, "{problems:?}");
    assert!(problems.iter().any(|p| p.starts_with("modelOverrides[b]：")), "{problems:?}");

    let mut obj = object(json!({"modelOverrides": "text", "vim": {}}));
    assert_eq!(drop_invalid(&mut obj).len(), 1);
    assert!(!obj.contains_key(KEY) && obj.contains_key("vim"));
    assert!(drop_invalid(&mut object(json!({}))).is_empty());
}

#[test]
fn entries_over_the_limit_are_dropped() {
    let entries: Map<String, Value> = (0..MAX_ENTRIES + 2).map(|i| (format!("m{i}"), json!("x"))).collect();
    let mut obj = object(json!({"modelOverrides": entries}));
    let problems = drop_invalid(&mut obj);
    assert_eq!(obj["modelOverrides"].as_object().unwrap().len(), MAX_ENTRIES);
    assert!(problems.len() == 1 && problems[0].contains("已略過 2 個"), "{problems:?}");
}

#[test]
fn wire_model_falls_back_to_the_name() {
    let obj = object(json!({"modelOverrides": {"claude-opus-5": "moda/opus-5-2026"}}));
    let settings = Settings::from_obj(obj, Path::new("settings.json")).settings;
    assert_eq!(settings.wire_model("claude-opus-5"), "moda/opus-5-2026");
    assert_eq!(settings.wire_model("other"), "other");
    assert_eq!(Settings::default().wire_model("claude-opus-5"), "claude-opus-5");
}
