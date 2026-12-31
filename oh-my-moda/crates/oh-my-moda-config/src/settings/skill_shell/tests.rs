use super::*;
use serde_json::json;

fn run(layers: &[(&str, Value)]) -> (bool, Vec<String>) {
    let mut warnings = Vec::new();
    let layers: Vec<_> = layers
        .iter()
        .map(|(layer, v)| (*layer, Path::new("s.json"), parse(json!({KEY: v}).as_object().unwrap())))
        .collect();
    (disabled(&layers, &mut warnings), warnings)
}

/// AC-302-06：S11、S12、S19～S22，以及 `--settings`。
#[test]
fn layers_decide_in_order() {
    let (on, off) = (json!(true), json!(false));
    let cases: [(&[(&str, Value)], bool); 12] = [
        (&[], false),
        (&[("project", on.clone())], true),
        (&[("managed", on.clone()), ("local", off.clone())], true),
        (&[("managed", off.clone()), ("user", on.clone())], true),
        (&[("user", on.clone()), ("project", off.clone())], true),
        (&[("user", off.clone()), ("project", on.clone())], true),
        (&[("user", on.clone()), ("local", off.clone())], false),
        (&[("project", on.clone()), ("local", off.clone())], false),
        (&[("project", off.clone()), ("local", on.clone())], true),
        (&[("local", on.clone()), ("custom", off.clone())], false),
        (&[("local", off.clone()), ("custom", on.clone())], true),
        (&[("managed", on.clone()), ("custom", off.clone())], true),
    ];
    for (layers, want) in cases {
        assert_eq!(run(layers), (want, vec![]), "{layers:?}");
    }
}

/// 不合法的值：managed 視為 `true`，其他層忽略；都警告一次且不含內容。
#[test]
fn invalid_values() {
    let (disabled, warnings) = run(&[("managed", json!("secret"))]);
    assert!(disabled && warnings.len() == 1 && warnings[0].contains("視為 true"), "{warnings:?}");
    let (disabled, warnings) = run(&[("user", json!(true)), ("local", json!("secret"))]);
    assert!(disabled && warnings.len() == 1 && warnings[0].contains("忽略這個設定"), "{warnings:?}");
    let (disabled, warnings) = run(&[("user", json!(1))]);
    assert!(!disabled && warnings.len() == 1 && !warnings[0].contains('1'), "{warnings:?}");
}
