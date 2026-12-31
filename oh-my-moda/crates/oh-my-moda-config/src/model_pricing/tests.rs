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

#[test]
fn cc_format_multiplier_and_overrides() {
    let (p, w) = ModelPricing::from_value(&json!({
        "multiplier": 0.85,
        "overrides": {
            "claude-sonnet-4-6": {
                "input": 2.4, "output": 12, "cacheRead": 0.24, "cacheWrite5m": 3, "cacheWrite1h": 4.8
            }
        }
    }));
    assert!(p.configured);
    assert_eq!(p.multiplier, Some(0.85));
    assert!(w.is_empty(), "{w:?}");
    assert_eq!(
        p.rule_for("claude-sonnet-4-6"),
        Some(PriceRule::Rates(Rates {
            input: 2.4,
            output: 12.0,
            cache_read: 0.24,
            cache_write_5m: 3.0,
            cache_write_1h: 4.8,
        }))
    );
    assert_eq!(p.rule_for("other-model"), None);
}

#[test]
fn cc_multiplier_invalid_ignored_but_overrides_work() {
    for mult in [json!(0), json!(-1), json!(11), json!("x")] {
        let (p, w) = ModelPricing::from_value(&json!({
            "multiplier": mult,
            "overrides": {"m": {"input": 1, "output": 1, "cacheRead": 0, "cacheWrite5m": 1, "cacheWrite1h": 1}}
        }));
        assert_eq!(p.multiplier, None, "{mult} 應被忽略");
        assert_eq!(w.len(), 1, "{mult}: {w:?}");
        assert_eq!(
            p.rule_for("m"),
            Some(PriceRule::Rates(Rates {
                input: 1.0,
                output: 1.0,
                cache_read: 0.0,
                cache_write_5m: 1.0,
                cache_write_1h: 1.0,
            }))
        );
    }
}

#[test]
fn cc_override_missing_required_rate_discarded() {
    let (p, w) = ModelPricing::from_value(&json!({
        "overrides": {
            "a": {"input": 1, "cacheRead": 0, "cacheWrite5m": 1, "cacheWrite1h": 1},
            "b": {"input": 1, "output": 2, "cacheRead": 0, "cacheWrite5m": 1, "cacheWrite1h": 1}
        }
    }));
    assert_eq!(w.len(), 1, "{w:?}");
    assert!(w[0].contains("overrides.a"), "{w:?}");
    assert_eq!(p.rule_for("a"), None);
    assert_eq!(
        p.rule_for("b"),
        Some(PriceRule::Rates(Rates {
            input: 1.0,
            output: 2.0,
            cache_read: 0.0,
            cache_write_5m: 1.0,
            cache_write_1h: 1.0,
        }))
    );
}

#[test]
fn cc_cache_write_legacy_fills_both_writes() {
    // 只有 cacheWrite：兩種寫入相同。
    let (p, _) = ModelPricing::from_value(&json!({
        "overrides": {"m": {"input": 1, "output": 1, "cacheRead": 0, "cacheWrite": 3}}
    }));
    assert_eq!(
        p.rule_for("m"),
        Some(PriceRule::Rates(Rates {
            input: 1.0,
            output: 1.0,
            cache_read: 0.0,
            cache_write_5m: 3.0,
            cache_write_1h: 3.0,
        }))
    );
    // cacheWrite + cacheWrite1h：cacheWrite1h 覆寫 1 小時。
    let (p, _) = ModelPricing::from_value(&json!({
        "overrides": {"m": {"input": 1, "output": 1, "cacheRead": 0, "cacheWrite": 3, "cacheWrite1h": 5}}
    }));
    assert_eq!(
        p.rule_for("m"),
        Some(PriceRule::Rates(Rates {
            input: 1.0,
            output: 1.0,
            cache_read: 0.0,
            cache_write_5m: 3.0,
            cache_write_1h: 5.0,
        }))
    );
}

#[test]
fn cc_unrecognized_keys_warned_and_ignored() {
    let (p, w) = ModelPricing::from_value(&json!({
        "multiplier": 0.5,
        "m": 0.8,
        "overides": {}
    }));
    assert_eq!(p.multiplier, Some(0.5));
    assert_eq!(w.len(), 2, "{w:?}");
    assert!(w.iter().any(|x| x.contains("modelPricing.m")), "{w:?}");
    assert!(w.iter().any(|x| x.contains("modelPricing.overides")), "{w:?}");
    // "m" 被視為 Claude Code 格式的未認識鍵，不加入規則。
    assert_eq!(p.rule_for("m"), None);
}

#[test]
fn existing_format_preserved_after_d240() {
    // 單一數字。
    let (p, w) = ModelPricing::from_value(&json!(0.5));
    assert!(p.configured);
    assert!(w.is_empty());
    assert_eq!(p.rule_for("any"), Some(PriceRule::Multiplier(0.5)));
    // 各模型倍率 + *。
    let (p, w) = ModelPricing::from_value(&json!({"m": 0.5, "*": 0.8}));
    assert!(w.is_empty(), "{w:?}");
    assert_eq!(p.rule_for("m"), Some(PriceRule::Multiplier(0.5)));
    assert_eq!(p.rule_for("other"), Some(PriceRule::Multiplier(0.8)));
    // 只有 cacheWrite 的費率物件：兩種寫入相同。
    let (p, w) = ModelPricing::from_value(&json!({"moda-opus": {"input": 1, "output": 1, "cacheWrite": 3}}));
    assert!(w.is_empty(), "{w:?}");
    assert_eq!(
        p.rule_for("moda-opus"),
        Some(PriceRule::Rates(Rates {
            input: 1.0,
            output: 1.0,
            cache_read: 0.0,
            cache_write_5m: 3.0,
            cache_write_1h: 3.0,
        }))
    );
    // …PerMillion 別名。
    let (p, _) = ModelPricing::from_value(&json!({"m": {
        "inputPerMillion": 2, "outputPerMillion": 4, "cacheReadPerMillion": 0.4, "cacheWritePerMillion": 2
    }}));
    assert_eq!(
        p.rule_for("m"),
        Some(PriceRule::Rates(Rates {
            input: 2.0,
            output: 4.0,
            cache_read: 0.4,
            cache_write_5m: 2.0,
            cache_write_1h: 2.0,
        }))
    );
}
