//! D-192（REQ-067 AC-067-11、12、13、15、16）：`autoMode` 的 `$defaults` 展開與各來源串接。
//! 真實執行 `ommd auto-mode` 子命令，檢查 JSON 輸出與 critque 請求內容。
#![cfg(unix)]

use crate::d151_support::{Model, Run, Sandbox};
use oh_my_moda_config::settings::default_auto_mode_settings;
use serde_json::{json, Value};

const CATEGORIES: [&str; 4] = ["environment", "allow", "soft_deny", "hard_deny"];

fn builtin(category: &str) -> Vec<Value> {
    let all = serde_json::to_value(default_auto_mode_settings()).unwrap();
    all[category].as_array().unwrap().clone()
}

/// `parts` 中的 `內建` 換成該類別的全部內建規則。
fn expected(category: &str, parts: &[&str]) -> Value {
    let mut out = Vec::new();
    for part in parts {
        if *part == "內建" {
            out.extend(builtin(category));
        } else {
            out.push(json!(part));
        }
    }
    Value::Array(out)
}

fn layer(category: &str, rules: Value) -> Value {
    json!({"autoMode": {category: rules}})
}

fn config(sb: &Sandbox) -> Value {
    let run = sb.run(&["auto-mode", "config"]);
    assert!(run.ok, "{}", run.all());
    serde_json::from_str(&run.stdout).unwrap()
}

/// 使用者層、`--settings`（`OMMD_SETTINGS_FILE`）、managed 的 `allow`；`null` 表示沒設。
fn allow(user: Value, custom: Value, managed: Value) -> Value {
    let mut sb = Sandbox::new();
    sb.write("home/.ommd/settings.json", &layer("allow", user));
    sb.write("custom.json", &layer("allow", custom));
    sb.write("managed.json", &layer("allow", managed));
    let path = sb.path("custom.json").display().to_string();
    sb.set("OMMD_SETTINGS_FILE", &path);
    config(&sb)["allow"].clone()
}

/// 執行 `critique`；回傳結果與模型收到的全部請求。
fn critique(user: Value, managed: Value) -> (Run, String) {
    let model = Model::start(&[]);
    let mut sb = Sandbox::new();
    sb.write("home/.ommd/settings.json", &layer("allow", user));
    sb.write("managed.json", &layer("allow", managed));
    sb.set("OMMD_BASE_URL", &format!("http://127.0.0.1:{}", model.port));
    sb.set("OMMD_AUTH_TOKEN", "test-model-token");
    let run = sb.run(&["auto-mode", "critique"]);
    assert!(run.ok, "{}", run.all());
    let seen = model.seen.lock().unwrap().join("\n");
    (run, seen)
}

#[test]
fn every_category_expands_in_place_and_ignores_empty_arrays() {
    crate::isolated::isolated!();
    for category in CATEGORIES {
        let sb = Sandbox::new();
        sb.write("home/.ommd/settings.json", &layer(category, json!(["A", "$defaults", "B"])));
        assert_eq!(
            config(&sb)[category],
            expected(category, &["A", "內建", "B"]),
            "D1 {category}"
        );
        sb.write("home/.ommd/settings.json", &layer(category, json!([])));
        assert_eq!(
            config(&sb)[category],
            expected(category, &["內建"]),
            "D4 {category}"
        );
    }
}

#[test]
fn single_layer_rules() {
    crate::isolated::isolated!();
    let same = builtin("allow")[0].as_str().unwrap().to_string();
    let odd = [" $defaults", "$DEFAULTS", "$defaults ", "${defaults}", ""];
    let cases: [(&str, Value, Vec<&str>); 5] = [
        ("D2", json!(["$defaults", "A", "$defaults"]), vec!["內建", "A"]),
        ("D3", json!(["A"]), vec!["A"]),
        ("D5", json!(["A", "B", "A"]), vec!["A", "B", "A"]),
        ("D6", json!(["$defaults", same.as_str()]), vec!["內建", same.as_str()]),
        ("D7", json!(odd), odd.to_vec()),
    ];
    for (name, user, want) in cases {
        assert_eq!(
            allow(user, Value::Null, Value::Null),
            expected("allow", &want),
            "{name}"
        );
    }
}

#[test]
fn layers_are_concatenated_in_order() {
    crate::isolated::isolated!();
    let none = Value::Null;
    let cases: [(&str, [Value; 3], &[&str]); 9] = [
        ("D8", [json!(["U1", "X"]), json!(["F1", "X"]), json!(["M1", "X"])], &["U1", "X", "F1", "X", "M1", "X"]),
        ("D9", [json!(["$defaults", "U1"]), json!(["F1"]), none.clone()], &["內建", "U1", "F1"]),
        ("D10", [json!(["U1"]), json!(["F1", "$defaults"]), none.clone()], &["U1", "F1", "內建"]),
        ("D11a", [json!(["U1"]), none.clone(), json!(["M1", "$defaults"])], &["U1", "M1", "內建"]),
        ("D11b", [json!(["$defaults", "U1"]), none.clone(), json!(["M1"])], &["內建", "U1", "M1"]),
        (
            "D12",
            [json!(["$defaults", "U1"]), json!(["$defaults", "F1"]), json!(["$defaults", "M1"])],
            &["內建", "U1", "F1", "M1"],
        ),
        ("D13a", [json!([]), json!(["F1"]), none.clone()], &["F1"]),
        ("D13b", [json!(["U1"]), none.clone(), json!([])], &["U1"]),
        ("D13c", [none.clone(), none, json!([])], &["內建"]),
    ];
    for (name, [user, custom, managed], want) in cases {
        assert_eq!(
            allow(user, custom, managed),
            expected("allow", want),
            "{name}"
        );
    }
}

#[test]
fn categories_and_user_files_are_independent() {
    crate::isolated::isolated!();
    let mut sb = Sandbox::new();
    sb.write("home/.claude/settings.json", &layer("allow", json!(["C1"])));
    sb.write("home/.ommd/settings.json", &layer("allow", json!(["O1"])));
    sb.write("custom.json", &layer("soft_deny", json!(["F1"])));
    sb.write("managed.json", &layer("hard_deny", json!(["M1"])));
    let path = sb.path("custom.json").display().to_string();
    sb.set("OMMD_SETTINGS_FILE", &path);
    let all = config(&sb);
    assert_eq!(all["allow"], json!(["C1", "O1"]));
    assert_eq!(all["soft_deny"], json!(["F1"]));
    assert_eq!(all["hard_deny"], json!(["M1"]));
    assert_eq!(all["environment"], expected("environment", &["內建"]));
}

#[test]
fn critique_says_whether_custom_rules_add_or_replace() {
    crate::isolated::isolated!();
    let first = builtin("allow")[0].as_str().unwrap().to_string();
    let (_, seen) = critique(json!(["$defaults", "RULE-A"]), Value::Null);
    assert!(seen.contains("RULE-A") && seen.contains(&first) && seen.contains("加入內建規則"), "{seen}");
    assert!(!seen.contains("取代內建規則") && !seen.contains("$defaults"), "{seen}");
    let (_, seen) = critique(Value::Null, json!(["RULE-M"]));
    assert!(seen.contains("RULE-M") && seen.contains("取代內建規則"), "{seen}");
    assert!(!seen.contains("加入內建規則"), "{seen}");
}

#[test]
fn critique_without_custom_rules_sends_nothing() {
    crate::isolated::isolated!();
    for user in [json!([]), json!(["$defaults"])] {
        let (run, seen) = critique(user, Value::Null);
        assert!(run.stdout.contains("沒有自訂的 autoMode 規則"), "{}", run.all());
        assert_eq!(seen, "");
    }
}

/// T8（AC-067-13）：使用者層 `[U1]`、專案檔 `["$defaults","P1"]` → `auto-mode config` 的 `allow` 只有 U1。
/// 專案層的 autoMode 不被採用（project_auto_mode::strip），只保留使用者層。
#[test]
fn t8_user_layer_allow_only() {
    crate::isolated::isolated!();
    let mut sb = Sandbox::new();
    sb.write("home/.ommd/settings.json", &layer("allow", json!(["U1"])));
    sb.write("proj/ommd.json", &layer("allow", json!(["$defaults", "P1"])));
    let run = sb.run(&["auto-mode", "config"]);
    assert!(run.ok, "{}", run.all());
    let value: Value = serde_json::from_str(&run.stdout).unwrap();
    assert_eq!(value["allow"], json!(["U1"]), "{}", run.all());
}
