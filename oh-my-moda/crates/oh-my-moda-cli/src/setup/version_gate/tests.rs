use super::*;
use serde_json::json;

/// AC-340-05、07：依數值比較；等於上下限時允許；無效的值忽略。
#[test]
fn versions_are_compared_by_number_and_invalid_limits_are_ignored() {
    let blocked = |current: &str, settings: Value| problem(current, &settings).is_some();
    assert!(blocked("2.9.0", json!({"requiredMinimumVersion": "2.10.0"})));
    assert!(!blocked("2.10.0", json!({"requiredMinimumVersion": "2.9.0"})));
    assert!(blocked("2.10.0", json!({"requiredMaximumVersion": "2.9.0"})));
    assert!(!blocked("2.9.0", json!({"requiredMaximumVersion": "2.10.0"})));
    assert!(!blocked("2.9.0", json!({"requiredMinimumVersion": "2.9.0", "requiredMaximumVersion": "2.9.0"})));
    assert!(blocked("2.9.0-rc.1", json!({"requiredMinimumVersion": "2.9.0"})), "候選版低於正式版");
    for invalid in [json!("abc"), json!("3"), json!(""), json!(3), json!(null)] {
        let settings = json!({"requiredMinimumVersion": invalid, "requiredMaximumVersion": invalid});
        assert!(!blocked("2.9.0", settings), "{invalid}");
    }
}
