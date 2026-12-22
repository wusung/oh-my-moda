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
            cache_write: 0.0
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
