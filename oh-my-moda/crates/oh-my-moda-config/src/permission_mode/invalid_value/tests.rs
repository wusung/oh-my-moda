use super::*;
use serde_json::json;

fn reset_in(permissions: Value) -> (Value, Option<String>) {
    let mut obj = json!({ "permissions": permissions }).as_object().unwrap().clone();
    let failure = reset(&mut obj);
    (obj["permissions"].clone(), failure)
}

#[test]
fn only_the_mode_is_replaced() {
    for bad in [json!("bogus"), json!(""), json!("accept-edits"), json!(3), json!(null), json!(["plan"]), json!({})] {
        for key in ["defaultMode", "mode"] {
            let (after, failure) = reset_in(json!({key: bad, "deny": ["Bash(rm *)"], "prompts": "bogus"}));
            assert_eq!(after, json!({key: "default", "deny": ["Bash(rm *)"], "prompts": "bogus"}), "{key} {bad}");
            let failure = failure.unwrap();
            assert!(failure.starts_with("permissions.defaultMode：") && !failure.contains("bogus"), "{failure}");
            for value in ["acceptEdits", "auto", "bypassPermissions", "default", "dontAsk", "plan"] {
                assert!(failure.contains(&format!("\"{value}\"")), "{failure}");
            }
        }
    }
}

#[test]
fn valid_and_missing_values_are_untouched() {
    for permissions in [
        json!({"defaultMode": "plan"}),
        json!({"mode": "BypassPermissions"}),
        json!({"defaultMode": "accept"}),
        json!({"defaultMode": "plan", "mode": "bogus"}),
        json!({"deny": ["Read"]}),
        json!({}),
        json!([1]),
        json!("text"),
    ] {
        assert_eq!(reset_in(permissions.clone()), (permissions, None));
    }
    assert_eq!(reset(&mut Map::new()), None);
}
