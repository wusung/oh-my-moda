use super::super::Settings;
use super::*;

fn parse(json: &str) -> WorktreeSettings {
    serde_json::from_str::<Settings>(json).expect("settings parse").worktree
}

#[test]
fn default_matches_serde_default() {
    assert_eq!(WorktreeSettings::default().base_ref, "fresh");
    assert_eq!(parse("{}"), WorktreeSettings::default());
    assert_eq!(parse(r#"{"worktree": {}}"#), WorktreeSettings::default());
}

#[test]
fn accepts_documented_key_and_legacy_alias() {
    assert_eq!(parse(r#"{"worktree": {"baseRef": "head"}}"#).base_ref, "head");
    assert_eq!(parse(r#"{"worktree": {"base_ref": "head"}}"#).base_ref, "head");
}

fn normalized(json: serde_json::Value) -> serde_json::Value {
    let serde_json::Value::Object(obj) = json else { panic!("object") };
    serde_json::Value::Object(normalize_keys(obj))
}

#[test]
fn normalize_keys_unifies_spelling_and_drops_blank() {
    use serde_json::json;
    for (input, expected) in [
        (json!({"base_ref": "head"}), json!({"baseRef": "head"})),
        (json!({"base_ref": "head", "baseRef": "fresh"}), json!({"baseRef": "fresh"})),
        (json!({"base_ref": "head", "baseRef": " "}), json!({"baseRef": "head"})),
        (json!({"baseRef": "", "other": ""}), json!({"other": ""})),
    ] {
        assert_eq!(normalized(json!({"worktree": input})), json!({"worktree": expected}));
    }
    assert_eq!(normalized(json!({"worktree": "bad"})), json!({"worktree": "bad"}));
}
