use super::*;
use serde_json::json;
use std::collections::BTreeSet;

use crate::model_pricing::Rates;

fn pricing_with(providers: &[&str]) -> ModelPricing {
    ModelPricing {
        custom_providers: providers.iter().map(|s| s.to_string()).collect(),
        ..Default::default()
    }
}

const M: u64 = 1_000_000;

/// 五種用量各 1M tokens 的花費，不含 [`DATA_RESIDENCY_FACTOR`]。順序：input、output、快取讀取、寫入 5 分鐘、寫入 1 小時。
fn each(model: &str) -> [f64; 5] {
    let usages = [
        ModelUsage { input_tokens: M, ..Default::default() },
        ModelUsage { output_tokens: M, ..Default::default() },
        ModelUsage { cache_read_tokens: M, ..Default::default() },
        ModelUsage { cache_write_tokens: M, ..Default::default() },
        ModelUsage { cache_write_tokens: M, cache_write_1h_tokens: M, ..Default::default() },
    ];
    usages.map(|usage| cost(model, &usage))
}

fn cost(model: &str, usage: &ModelUsage) -> f64 {
    let (cost, managed) = model_cost(model, usage, &ModelPricing::default()).unwrap_or_else(|| panic!("{model} 沒有單價"));
    assert!(!managed);
    cost / DATA_RESIDENCY_FACTOR
}

fn assert_close(actual: &[f64], expected: &[f64], what: &str) {
    assert!(actual.iter().zip(expected).all(|(a, b)| (a - b).abs() < 1e-9), "{what}：{actual:?} != {expected:?}");
}

/// 官方價格頁的每一列。
#[test]
fn every_listed_model_uses_the_official_prices() {
    let rows: &[(&str, [f64; 5])] = &[
        ("claude-fable-5-2", [8.0, 40.0, 0.20, 10.0, 16.0]),
        ("claude-fable-5-1", [10.0, 50.0, 0.25, 12.5, 20.0]),
        ("claude-fable-5", [10.0, 50.0, 1.0, 12.5, 20.0]),
        ("claude-opus-5-6", [4.0, 20.0, 0.20, 5.0, 8.0]),
        ("claude-opus-5-5", [4.0, 20.0, 0.20, 5.0, 8.0]),
        ("claude-opus-5", [5.0, 25.0, 0.50, 6.25, 10.0]),
        ("claude-opus-4-8", [5.0, 25.0, 0.50, 6.25, 10.0]),
        ("claude-opus-4-7", [5.0, 25.0, 0.50, 6.25, 10.0]),
        ("claude-opus-4-6", [5.0, 25.0, 0.50, 6.25, 10.0]),
        ("claude-opus-4-5", [5.0, 25.0, 0.50, 6.25, 10.0]),
        ("claude-opus-4-1", [15.0, 75.0, 1.50, 18.75, 30.0]),
        ("claude-opus-4", [15.0, 75.0, 1.50, 18.75, 30.0]),
        ("claude-sonnet-5-6", [2.0, 10.0, 0.10, 2.50, 4.0]),
        ("claude-sonnet-5-5", [2.0, 10.0, 0.10, 2.50, 4.0]),
        ("claude-sonnet-5", [2.0, 10.0, 0.20, 2.50, 4.0]),
        ("claude-sonnet-4-6", [3.0, 15.0, 0.30, 3.75, 6.0]),
        ("claude-sonnet-4-5", [3.0, 15.0, 0.30, 3.75, 6.0]),
        ("claude-sonnet-4", [3.0, 15.0, 0.30, 3.75, 6.0]),
        ("claude-haiku-5-5", [0.10, 0.50, 0.01, 0.125, 0.20]),
        ("claude-haiku-4-5", [1.0, 5.0, 0.10, 1.25, 2.0]),
    ];
    for (model, expected) in rows {
        assert_close(&each(model), expected, model);
    }
}

#[test]
fn provider_prefixes_dates_and_dotted_versions_match_the_same_row() {
    for (alias, model) in [
        ("claude-opus-4.5", "claude-opus-4-5"),
        ("anthropic/claude-sonnet-4.5", "claude-sonnet-4-5"),
        ("claude-haiku-4-5-20251001", "claude-haiku-4-5"),
        ("claude-opus-4-20250514", "claude-opus-4"),
        ("us.anthropic.claude-opus-4-5-20251101-v1:0", "claude-opus-4-5"),
        ("claude-sonnet-4-5@20250929", "claude-sonnet-4-5"),
        ("Claude-Opus-5-6[1m]", "claude-opus-5-6"),
        ("claude-3-5-haiku-latest", "claude-haiku-3.5"),
    ] {
        assert_eq!(model_price(alias), model_price(model), "{alias}");
        assert!(model_price(alias).is_some(), "{alias}");
    }
}

/// 名稱含系列名稱、但不在表中的模型沒有單價。
#[test]
fn unlisted_models_have_no_price() {
    for model in ["moda-opus", "moda-haiku", "claude-opus-9", "claude-opus-5-7", "my-claude-opus-5", "claude-opus", "nim/nemotron", ""] {
        assert_eq!(model_price(model), None, "{model}");
        assert!(model_cost(model, &ModelUsage { input_tokens: M, ..Default::default() }, &ModelPricing::default()).is_none(), "{model}");
    }
}

/// Haiku 5.5 逐次請求依提示長度分級，快取讀寫計入長度；累計超過門檻不算。
#[test]
fn long_prompts_are_priced_per_request() {
    let request = |input, read, write| ModelUsage { input_tokens: input, output_tokens: 1000, cache_read_tokens: read, cache_write_tokens: write, ..Default::default() };
    let total = |requests: &[ModelUsage]| {
        let mut usage = ModelUsage::default();
        requests.iter().for_each(|r| usage.add_request(r));
        cost("claude-haiku-5-5", &usage) * 1e6
    };
    let short = |r: &ModelUsage| r.input_tokens as f64 * 0.10 + 1000.0 * 0.50 + r.cache_read_tokens as f64 * 0.01 + r.cache_write_tokens as f64 * 0.125;
    let long = |r: &ModelUsage| r.input_tokens as f64 * 0.50 + 1000.0 * 2.50 + r.cache_read_tokens as f64 * 0.05 + r.cache_write_tokens as f64 * 0.625;
    let (a, b, c, d) = (request(60_000, 0, 0), request(100_000, 0, 0), request(100_001, 0, 0), request(1, 60_000, 40_000));
    let actual = [total(&[a.clone(), a.clone()]), total(&[b.clone()]), total(&[c.clone()]), total(&[d.clone()]), total(&[a.clone(), c.clone()])];
    assert_close(&actual, &[2.0 * short(&a), short(&b), long(&c), long(&d), short(&a) + long(&c)], "Haiku 5.5");
    // 對照：不分級的模型，長提示照一般單價。
    let mut usage = ModelUsage::default();
    usage.add_request(&c);
    assert_close(&[cost("claude-haiku-4-5", &usage) * 1e6], &[100_001.0 + 5000.0], "Haiku 4.5");
}

/// `modelPricing` 照舊：費率的 `cacheWrite` 用於兩種寫入；倍率乘在新的單價上，對沒有單價的模型無效。
#[test]
fn managed_pricing_still_applies() {
    let usage = ModelUsage { cache_write_tokens: 2 * M, cache_write_1h_tokens: M, ..Default::default() };
    let (rates, _) = ModelPricing::from_value(&json!({"moda-opus": {"input": 1, "output": 1, "cacheWrite": 3}}));
    let (value, managed) = model_cost("moda-opus", &usage, &rates).unwrap();
    assert!(managed);
    assert_close(&[value], &[6.0 * DATA_RESIDENCY_FACTOR], "費率");
    let (half, _) = ModelPricing::from_value(&json!(0.5));
    let (value, _) = model_cost("claude-opus-5-6", &usage, &half).unwrap();
    assert_close(&[value], &[6.5 * DATA_RESIDENCY_FACTOR], "倍率");
    assert!(model_cost("moda-opus", &usage, &half).is_none());
}

/// FR-323-24/26/27：自訂供應商的計價只採用以完整名稱設定的絕對費率。
#[test]
fn sa365_custom_provider_no_price_without_rates() {
    let pricing = pricing_with(&["acme"]);
    // 定義 acme 後，acme/claude-opus-5 無絕對費率 → None
    assert_eq!(effective_price("acme/claude-opus-5", &pricing), None);
    // anthropic/claude-opus-5（moda）仍有單價
    assert!(effective_price("anthropic/claude-opus-5", &pricing).is_some());
}

#[test]
fn sa365_custom_provider_rates_adopted() {
    let mut pricing = pricing_with(&["acme"]);
    pricing.rules.insert(
        "acme/claude-opus-5".to_string(),
        PriceRule::Rates(Rates {
            input: 3.0,
            output: 15.0,
            cache_read: 0.3,
            cache_write_5m: 3.75,
            cache_write_1h: 3.75,
        }),
    );
    let (price, _factor, managed) = effective_price("acme/claude-opus-5", &pricing).unwrap();
    assert!(managed);
    assert_close(&[price.input_per_million, price.output_per_million], &[3.0, 15.0], "費率");
}

#[test]
fn sa365_custom_provider_star_or_multiplier_none() {
    let mut pricing = pricing_with(&["acme"]);
    pricing.fallback = Some(PriceRule::Multiplier(0.5));
    // 只設 `*` 或倍率 → None
    assert_eq!(effective_price("acme/claude-opus-5", &pricing), None);
}

#[test]
fn sa365_custom_provider_undefined_same_as_before() {
    // 沒有定義 acme → 與修改前相同（去掉 provider 前綴後查內建表）。
    let pricing = ModelPricing::default();
    assert_eq!(
        effective_price("acme/claude-opus-5", &pricing),
        effective_price("claude-opus-5", &pricing)
    );
    assert!(effective_price("anthropic/claude-opus-5", &pricing).is_some());
}

#[test]
fn cc_overrides_applies_multiplier_to_rates() {
    // AC-081-06：overrides 單價乘上全域 multiplier。
    let pricing = ModelPricing::from_value(&json!({
        "multiplier": 0.85,
        "overrides": {
            "claude-sonnet-4-6": {
                "input": 2.4, "output": 12, "cacheRead": 0.24, "cacheWrite5m": 3, "cacheWrite1h": 4.8
            }
        }
    }))
    .0;
    let (price, factor, managed) = effective_price("claude-sonnet-4-6", &pricing).unwrap();
    assert!(managed);
    assert!((factor - 0.85).abs() < 1e-9);
    assert!((price.input_per_million - 2.4).abs() < 1e-9);
    assert!((price.output_per_million - 12.0).abs() < 1e-9);
    assert!((price.cache_read_per_million - 0.24).abs() < 1e-9);
    assert!((price.cache_write_per_million - 3.0).abs() < 1e-9);
    assert!((price.cache_write_1h_per_million - 4.8).abs() < 1e-9);
}

#[test]
fn cc_multiplier_only_applies_to_list_price() {
    // AC-081-07：只有 multiplier → 有 list price 的模型費率變半，標記為組織費率。
    let (pricing, w) = ModelPricing::from_value(&json!(0.5));
    assert!(w.is_empty(), "{w:?}");
    let (price, factor, managed) = effective_price("claude-opus-4-5", &pricing).unwrap();
    assert!(managed);
    assert!((factor - 0.5).abs() < 1e-9);
    assert!((price.input_per_million - 5.0).abs() < 1e-9);
}

#[test]
fn cc_invalid_multiplier_ignored() {
    // AC-081-07：multiplier 為 0／-1／11／"x" → 警告並忽略，維持 list price。
    for mult in [json!(0), json!(-1), json!(11), json!("x")] {
        let (pricing, w) = ModelPricing::from_value(&json!({"multiplier": mult}));
        assert_eq!(w.len(), 1, "{mult}: {w:?}");
        let (price, factor, managed) = effective_price("claude-opus-4-5", &pricing).unwrap();
        assert!(!managed, "{mult} 不應標記為組織費率");
        assert!((factor - 1.0).abs() < 1e-9, "{mult}: {factor}");
        assert!((price.input_per_million - 5.0).abs() < 1e-9);
    }
}

#[test]
fn cc_legacy_cache_write_single_fills_both_in_cost() {
    // AC-081-11：只有 cacheWrite 的費率物件，兩種寫入同價。
    let (pricing, w) = ModelPricing::from_value(&json!({"moda-opus": {"input": 1, "output": 1, "cacheWrite": 3}}));
    assert!(w.is_empty(), "{w:?}");
    let (price, factor, managed) = effective_price("moda-opus", &pricing).unwrap();
    assert!(managed);
    assert!((factor - 1.0).abs() < 1e-9);
    assert!((price.cache_write_per_million - 3.0).abs() < 1e-9);
    assert!((price.cache_write_1h_per_million - 3.0).abs() < 1e-9);
}
