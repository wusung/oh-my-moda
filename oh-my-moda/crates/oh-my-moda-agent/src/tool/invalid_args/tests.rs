use super::error;
use serde_json::{json, Value};

#[test]
fn only_a_lone_raw_string_is_invalid() {
    let message = error("bash", &json!({"_raw_arguments": "{bad"})).unwrap();
    assert!(message.contains("tool bash are not valid JSON"), "{message}");
    for args in [json!({}), json!({"command": "ls"}), json!({"_raw_arguments": "{bad", "command": "ls"}), json!({"_raw_arguments": 1}), Value::Null] {
        assert_eq!(error("bash", &args), None, "{args}");
    }
}
