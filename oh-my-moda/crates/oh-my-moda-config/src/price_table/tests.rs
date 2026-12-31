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

/// 五種用量各 1M tokens，依序為 [`each`] 的順序。
fn costs(model: &str, pricing: &ModelPricing) -> Option<Vec<f64>> {
    let usages = [
        ModelUsage { input_tokens: M, ..Default::default() },
        ModelUsage { output_tokens: M, ..Default::default() },
        ModelUsage { cache_read_tokens: M, ..Default::default() },
        ModelUsage { cache_write_tokens: M, ..Default::default() },
        ModelUsage { cache_write_tokens: M, cache_write_1h_tokens: M, ..Default::default() },
    ];
    usages.iter().map(|usage| model_cost(model, usage, pricing).map(|(cost, managed)| { assert!(managed, "{model}"); cost })).collect()
}

fn cc(value: serde_json::Value) -> ModelPricing {
    let (pricing, warnings) = ModelPricing::from_value(&value);
    assert!(warnings.is_empty(), "{warnings:?}");
    pricing
}

fn row(rate: f64) -> serde_json::Value {
    json!({"input": rate, "output": rate, "cacheRead": rate, "cacheWrite5m": rate, "cacheWrite1h": rate})
}

/// AC-081-06：`overrides` 照寫的值，乘 `multiplier`，不乘 1.1。沒有列出的模型維持原計算再乘 `multiplier`。
#[test]
fn overrides_are_used_as_written() {
    let pricing = cc(json!({"multiplier": 0.85, "overrides": {"claude-sonnet-4-6": {
        "input": 2.4, "output": 12, "cacheRead": 0.24, "cacheWrite5m": 3, "cacheWrite1h": 4.8}}}));
    assert_close(&costs("claude-sonnet-4-6", &pricing).unwrap(), &[2.04, 10.20, 0.204, 2.55, 4.08], "overrides");
    let other = [5.0, 25.0, 0.50, 6.25, 10.0].map(|list| list * DATA_RESIDENCY_FACTOR * 0.85);
    assert_close(&costs("claude-opus-4-5", &pricing).unwrap(), &other, "沒有列出的模型");
}

/// AC-081-07：只有 `multiplier` 時為原費用的一半；沒有單價的模型仍無法計算。
#[test]
fn multiplier_applies_to_every_priced_model() {
    let pricing = cc(json!({"multiplier": 0.5}));
    let half = [5.0, 25.0, 0.50, 6.25, 10.0].map(|list| list * DATA_RESIDENCY_FACTOR * 0.5);
    assert_close(&costs("claude-opus-4-5", &pricing).unwrap(), &half, "multiplier");
    assert!(costs("moda-opus", &pricing).is_none());
}

/// AC-081-09：內建模型的 ID 也適用帶日期與雲端供應商的 ID；其他鍵只適用完全相同的名稱。
#[test]
fn builtin_ids_cover_dated_and_cloud_ids() {
    let pricing = cc(json!({"overrides": {
        "claude-sonnet-4-6": row(1.0), "claude-sonnet-4-6-20260101": row(2.0), "claude-opus-4-5-20251101": row(3.0), "my-alias": row(4.0)}}));
    let input = |model: &str| effective_price(model, &pricing).map(|(price, _, managed)| (price.input_per_million, managed));
    for model in ["claude-sonnet-4-6", "claude-sonnet-4.6", "claude-sonnet-4-6-20260202", "us.anthropic.claude-sonnet-4-6-v1:0", "claude-sonnet-4-6@20260202"] {
        assert_eq!(input(model), Some((1.0, true)), "{model}");
    }
    assert_eq!(input("claude-sonnet-4-6-20260101"), Some((2.0, true)), "完全相同者優先");
    assert_eq!(input("claude-sonnet-4-5"), Some((3.0, false)), "其他模型用 list price");
    assert_eq!(input("claude-opus-4-5"), Some((5.0, false)), "帶日期的鍵不適用其他 ID");
    assert_eq!((input("my-alias"), input("my-alias-2")), (Some((4.0, true)), None));
}

/// 自訂供應商的模型只比對完全相同的鍵，單價也乘 `multiplier`。
#[test]
fn custom_providers_need_their_exact_name() {
    let providers = pricing_with(&["acme"]).custom_providers;
    let price = |value| {
        let pricing = ModelPricing { custom_providers: providers.clone(), ..cc(value) };
        effective_price("acme/claude-opus-5", &pricing).map(|(price, factor, managed)| (price.input_per_million, factor, managed))
    };
    assert_eq!(price(json!({"multiplier": 0.5, "overrides": {"claude-opus-5": row(3.0)}})), None);
    assert_eq!(price(json!({"multiplier": 0.5, "overrides": {"acme/claude-opus-5": row(3.0)}})), Some((3.0, 0.5, true)));
}

/// AC-081-10：`longPrompt` 依單次請求的提示判斷，不看累計。
#[test]
fn long_prompt_rates_follow_each_request() {
    let mut haiku = row(1.0);
    haiku["longPrompt"] = row(7.0);
    haiku["longPrompt"]["abovePromptTokens"] = json!(100_000);
    let pricing = cc(json!({"overrides": {"claude-haiku-5-5": haiku}}));
    let total = |prompts: &[u64]| {
        let mut usage = ModelUsage::default();
        prompts.iter().for_each(|input| usage.add_request(&ModelUsage { input_tokens: *input, ..Default::default() }));
        model_cost("claude-haiku-5-5", &usage, &pricing).unwrap().0 * 1e6
    };
    assert_close(&[total(&[60_000, 60_000]), total(&[100_000]), total(&[100_001])], &[120_000.0, 100_000.0, 700_007.0], "longPrompt");
}
