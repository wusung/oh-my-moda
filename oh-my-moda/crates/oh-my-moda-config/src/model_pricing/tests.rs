//! Unit tests for managed settings `modelPricing`（REQ-081 FR-081-02）。

use super::*;
use serde_json::json;

#[test]
fn number_is_global_multiplier() {
    let (p, w) = ModelPricing::from_value(&json!(0.5));
    assert!(p.configured);
    assert!(w.is_empty());
    assert_eq!(p.rule_for("any-model"), Some(PriceRule::Multiplier(0.5)));
}

#[test]
fn object_per_model_and_wildcard() {
    let (p, _) = ModelPricing::from_value(&json!({
        "claude-sonnet-4.5": {"input": 1.0, "output": 2.0},
        "*": 0.8
    }));
    assert_eq!(
        p.rule_for("claude-sonnet-4.5"),
        Some(PriceRule::Rates(Rates {
            input: 1.0,
            output: 2.0,
            cache_read: 0.0,
            cache_write_5m: 0.0,
            cache_write_1h: 0.0
        }))
    );
    assert_eq!(p.rule_for("other"), Some(PriceRule::Multiplier(0.8)));
}

#[test]
fn invalid_values_are_ignored_with_warning() {
    let (p, w) = ModelPricing::from_value(&json!("cheap"));
    assert!(!p.configured);
    assert_eq!(w.len(), 1);
    let (p, w) = ModelPricing::from_value(&json!({"m": -1}));
    assert!(!p.configured);
    assert_eq!(w.len(), 1);
}

#[test]
fn load_from_path_reads_model_pricing_key() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("managed-settings.json");
    std::fs::write(&path, r#"{"modelPricing": 0.5}"#).unwrap();
    let (p, _) = load_from_path(&path);
    assert_eq!(p.rule_for("x"), Some(PriceRule::Multiplier(0.5)));
    let (missing, _) = load_from_path(&dir.path().join("none.json"));
    assert!(!missing.configured);
}

fn rates([input, output, cache_read, cache_write_5m, cache_write_1h]: [f64; 5]) -> Rates {
    Rates { input, output, cache_read, cache_write_5m, cache_write_1h }
}

/// 只設定模型 `m` 的一列 `overrides`，回傳採用的費率與警告。
fn one(row: Value) -> (Option<Override>, Vec<String>) {
    let (pricing, warnings) = ModelPricing::from_value(&json!({"overrides": {"m": row}}));
    (pricing.overrides.get("m").copied(), warnings)
}

/// AC-081-07：`multiplier` 的範圍；無效時 `overrides` 照常生效。
#[test]
fn multiplier_must_be_in_range() {
    let row = json!({"input": 1, "output": 1, "cacheRead": 0, "cacheWrite": 1});
    for (value, valid) in [(json!(0.01), true), (json!(10), true), (json!(0), false), (json!(-1), false), (json!(11), false), (json!("x"), false), (json!(null), false)] {
        let (pricing, warnings) = ModelPricing::from_value(&json!({"multiplier": value, "overrides": {"m": row}}));
        assert_eq!(pricing.multiplier.is_some(), valid, "{value}");
        assert_eq!(pricing.overrides.len(), 1, "{value}");
        let expected: &[&str] = if valid { &[] } else { &["modelPricing.multiplier：必須大於 0 且不超過 10，已忽略"] };
        assert_eq!(warnings, expected, "{value}");
    }
    let (pricing, _) = ModelPricing::from_value(&json!({"multiplier": 11}));
    assert!(!pricing.configured);
}

/// AC-081-08：`cacheWrite` 只填入沒有寫的寫入欄位。
#[test]
fn cache_write_fills_the_missing_rates() {
    for (row, expected) in [
        (json!({"input": 1, "output": 2, "cacheRead": 0.1, "cacheWrite": 3}), [1.0, 2.0, 0.1, 3.0, 3.0]),
        (json!({"input": 1, "output": 2, "cacheRead": 0.1, "cacheWrite": 3, "cacheWrite1h": 5}), [1.0, 2.0, 0.1, 3.0, 5.0]),
        (json!({"input": 1, "output": 2, "cacheRead": 0.1, "cacheWrite": 3, "cacheWrite5m": 5}), [1.0, 2.0, 0.1, 5.0, 3.0]),
    ] {
        assert_eq!(one(row.clone()), (Some(Override { rates: rates(expected), long_prompt: None }), vec![]), "{row}");
        let (pricing, warnings) = ModelPricing::from_value(&json!({"m": row}));
        assert_eq!((pricing.rule_for("m"), warnings), (Some(PriceRule::Rates(rates(expected))), vec![]), "既有格式：{row}");
    }
}

/// 無效的列單獨捨棄，警告寫出鍵的路徑與原因；其他列照用。
#[test]
fn an_invalid_row_is_dropped_with_its_reason() {
    let good = json!({"input": 1, "output": 2, "cacheRead": 0, "cacheWrite5m": 1, "cacheWrite1h": 10000});
    let with = |key: &str, value: Value| {
        let mut row = good.clone();
        row[key] = value;
        row
    };
    let mut no_output = good.clone();
    no_output.as_object_mut().unwrap().remove("output");
    let range = |key: &str| format!("modelPricing.overrides.m.{key}：必須是 0 到 10000 的數字，已忽略 modelPricing.overrides.m");
    for (row, warning) in [
        (no_output, "modelPricing.overrides.m：缺少 output，已忽略".to_string()),
        (json!({"input": 1, "output": 1, "cacheRead": 1}), "modelPricing.overrides.m：缺少 cacheWrite5m、cacheWrite1h，已忽略".to_string()),
        (with("input", json!(-1)), range("input")),
        (with("output", json!(10001)), range("output")),
        (with("cacheRead", json!("1")), range("cacheRead")),
        (with("cacheWrite", json!("1")), range("cacheWrite")),
        (json!(0.5), "modelPricing.overrides.m：必須是費率物件，已忽略".to_string()),
    ] {
        let (pricing, warnings) = ModelPricing::from_value(&json!({"overrides": {"m": row, "other": good}}));
        assert_eq!(pricing.overrides.keys().collect::<Vec<_>>(), ["other"], "{row}");
        assert_eq!(warnings, [warning], "{row}");
    }
    // 無效的 `cacheWrite5m` 不以 `cacheWrite` 代替。
    let mut row = with("cacheWrite5m", json!("1"));
    row["cacheWrite"] = json!(3);
    assert_eq!(one(row), (None, vec![range("cacheWrite5m")]));
}

/// AC-081-12：CC 格式中無法辨識的鍵各警告一次，包括既有格式的模型鍵與別名。
#[test]
fn unknown_keys_are_reported_once() {
    let row = json!({"input": 1, "output": 1, "cacheRead": 0, "cacheWrite": 1, "inputPerMillion": 2, "longPrompt": {}});
    let (pricing, warnings) = ModelPricing::from_value(&json!({"multiplier": 0.5, "m": 0.8, "overides": {}, "overrides": {"m": row}}));
    assert_eq!((pricing.multiplier, pricing.rule_for("m"), pricing.overrides.len()), (Some(0.5), None, 1));
    let expected = ["modelPricing.m", "modelPricing.overides", "modelPricing.overrides.m.inputPerMillion", "modelPricing.overrides.m.longPrompt"];
    assert_eq!(warnings, expected.map(|path| format!("{path}：無法辨識，已忽略")));
    let (pricing, warnings) = ModelPricing::from_value(&json!({"overrides": [1]}));
    assert!(!pricing.configured);
    assert_eq!(warnings, ["modelPricing.overrides：必須是物件，已忽略"]);
}

/// `longPrompt` 只用於 Haiku 5.5；無效時只捨棄 `longPrompt`，該列照用。
#[test]
fn long_prompt_is_checked_separately() {
    let base = json!({"input": 1, "output": 1, "cacheRead": 1, "cacheWrite": 1});
    let long = |above: Value| {
        let mut long = base.clone();
        long["abovePromptTokens"] = above;
        long
    };
    let mut incomplete = long(json!(100_000));
    incomplete.as_object_mut().unwrap().remove("input");
    let path = "modelPricing.overrides.claude-haiku-5-5.longPrompt";
    for (long, warning) in [
        (long(json!(100_000)), None),
        (long(json!(50_000)), Some(format!("{path}.abovePromptTokens：必須是 100000，已忽略 longPrompt"))),
        (base.clone(), Some(format!("{path}.abovePromptTokens：必須是 100000，已忽略 longPrompt"))),
        (incomplete, Some(format!("{path}：缺少 input，已忽略"))),
    ] {
        let mut row = base.clone();
        row["longPrompt"] = long.clone();
        let (pricing, warnings) = ModelPricing::from_value(&json!({"overrides": {"claude-haiku-5-5": row}}));
        assert_eq!(pricing.overrides["claude-haiku-5-5"].long_prompt.is_some(), warning.is_none(), "{long}");
        assert_eq!(warnings, Vec::from_iter(warning), "{long}");
    }
}

/// AC-081-11：既有格式照舊可用。
#[test]
fn the_existing_format_is_unchanged() {
    let (pricing, warnings) = ModelPricing::from_value(&json!({"m": 0.5, "*": 0.8}));
    assert!(warnings.is_empty(), "{warnings:?}");
    assert_eq!((pricing.rule_for("m"), pricing.rule_for("x")), (Some(PriceRule::Multiplier(0.5)), Some(PriceRule::Multiplier(0.8))));
    let (pricing, warnings) = ModelPricing::from_value(&json!({"m": {
        "inputPerMillion": 2, "outputPerMillion": 4, "cacheReadPerMillion": 0.4, "cacheWritePerMillion": 3}}));
    assert_eq!((pricing.rule_for("m"), warnings), (Some(PriceRule::Rates(rates([2.0, 4.0, 0.4, 3.0, 3.0]))), vec![]));
}

/// FR-081-10：既有格式缺少的費率以 0 計並說明；無效的值使該模型的費率整筆忽略。
#[test]
fn problems_in_the_existing_format_are_reported() {
    let invalid = |key: &str| (None, format!("modelPricing.m.{key}：必須是 0 以上的數字，已忽略這個模型的費率"));
    let partial = Some(PriceRule::Rates(rates([1.0, 2.0, 0.0, 3.0, 3.0])));
    for (value, (rule, warning)) in [
        (json!({"input": 1, "output": 2, "cacheWrite": 3}), (partial, "modelPricing.m：沒有設定 cacheRead，以 0 計".to_string())),
        (json!({"input": 1, "output": 2, "cacheRead": 0, "cacheWrite": 3, "cached": 1}), (partial, "modelPricing.m.cached：無法辨識，已忽略".to_string())),
        (json!({"input": 1, "output": 2, "cacheRead": 0, "cacheWrite": "3"}), invalid("cacheWrite")),
        (json!({"input": 1, "output": 2, "cacheRead": 0, "cacheWrite": 3, "cacheWrite1h": -1}), invalid("cacheWrite1h")),
        (json!("x"), (None, "modelPricing.m：必須是 0 以上的倍率或費率物件，已忽略".to_string())),
    ] {
        let (pricing, warnings) = ModelPricing::from_value(&json!({"m": value}));
        assert_eq!((pricing.rule_for("m"), warnings), (rule, vec![warning]), "{value}");
    }
}
