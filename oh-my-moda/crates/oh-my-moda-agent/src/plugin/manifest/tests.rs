use super::{check, FIELDS};
use serde_json::json;

fn errors(field: &str, value: serde_json::Value) -> usize {
    let mut manifest = json!({"name": "p"});
    manifest[field] = value;
    let found = check(&manifest);
    assert!(found.errors.iter().all(|e| e.starts_with(field)), "{found:?}");
    found.errors.len()
}

#[test]
fn fields_are_sorted_and_unique() {
    assert!(FIELDS.windows(2).all(|w| w[0].0 < w[1].0));
}

/// 對照 CC 2.1.358 實測：各欄位接受與拒絕的型別。
#[test]
fn accepted_types_match_claude_code() {
    let (text, texts, object, objects) = (json!("./x"), json!(["./x"]), json!({}), json!([{}]));
    // 依序為：字串、字串陣列、物件、物件陣列是否接受。
    for (field, want) in [
        ("version", [true, false, false, false]),
        ("keywords", [false, true, false, false]),
        ("userConfig", [false, false, true, false]),
        ("channels", [false, false, false, true]),
        ("dependencies", [false, true, false, true]),
        ("skills", [true, true, false, false]),
        ("commands", [true, true, true, false]),
        ("hooks", [true, true, true, true]),
        ("monitors", [true, false, false, true]),
    ] {
        let got = [&text, &texts, &object, &objects].map(|v| errors(field, v.clone()) == 0);
        assert_eq!(got, want, "{field}");
        for bad in [json!(5), json!(null), json!([5])] {
            assert_eq!(errors(field, bad.clone()), 1, "{field} {bad}");
        }
    }
    assert_eq!(errors("defaultEnabled", json!(true)), 0);
    assert_eq!(errors("icon", json!(5)), 0);
}

#[test]
fn unknown_field_name_is_escaped() {
    let found = check(&json!({"name": "p", "a\u{1b}[31m": 1}));
    assert!(found.errors.is_empty() && !found.warnings[0].contains('\u{1b}'), "{found:?}");
}
