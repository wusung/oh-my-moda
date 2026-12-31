use super::*;
use serde_json::json;

const M: u64 = 1_000_000;

fn pricing(value: serde_json::Value) -> ModelPricing {
    let (pricing, warnings) = ModelPricing::from_value(&value);
    assert!(warnings.is_empty(), "{warnings:?}");
    pricing
}

#[track_caller]
fn assert_cost(got: (f64, CostBasis), cost: f64, basis: CostBasis) {
    assert!((got.0 - cost).abs() < 1e-9 && got.1 == basis, "{got:?}，預期 {cost} {basis:?}");
}

/// AC-034-10：沒有單價時的五種預設價，不乘 1.1。
#[test]
fn unknown_model_uses_the_default_price() {
    let rows = [
        (ModelUsage { input_tokens: M, ..Default::default() }, 4.0),
        (ModelUsage { output_tokens: M, ..Default::default() }, 20.0),
        (ModelUsage { cache_read_tokens: M, ..Default::default() }, 0.20),
        (ModelUsage { cache_write_tokens: M, ..Default::default() }, 5.0),
        (ModelUsage { cache_write_tokens: M, cache_write_1h_tokens: M, ..Default::default() }, 8.0),
    ];
    for (usage, expected) in rows {
        assert_cost(run_cost_usd("some-unknown-model", &usage, &ModelPricing::default()), expected, CostBasis::Unknown);
    }
}

/// AC-034-11：`modelPricing` 優先於內建價格表，都沒有時才用預設價。
#[test]
fn price_sources_in_order() {
    let usage = ModelUsage { input_tokens: M, ..Default::default() };
    let rates = pricing(json!({"claude-opus-5-6": {"input": 7, "output": 9, "cacheRead": 0, "cacheWrite": 0}}));
    assert_cost(run_cost_usd("claude-opus-5-6", &usage, &rates), 7.0, CostBasis::Managed);
    let half = pricing(json!(0.5));
    assert_cost(run_cost_usd("claude-opus-4-5", &usage, &half), 2.5, CostBasis::Managed);
    assert_cost(run_cost_usd("claude-opus-4-5", &usage, &ModelPricing::default()), 5.0, CostBasis::List);
    // 倍率需要牌價才能計算；沒有牌價的模型仍用預設價。
    assert_cost(run_cost_usd("some-unknown-model", &usage, &half), 4.0, CostBasis::Unknown);
}

/// 長提示分級逐次請求判斷。
#[test]
fn long_prompt_requests_use_their_own_price() {
    let mut usage = ModelUsage::default();
    usage.add_request(&ModelUsage { input_tokens: 100_000, ..Default::default() });
    usage.add_request(&ModelUsage { input_tokens: 200_000, ..Default::default() });
    let expected = 0.1 * 0.10 + 0.2 * 0.50;
    assert_cost(run_cost_usd("claude-haiku-5-5", &usage, &ModelPricing::default()), expected, CostBasis::List);
}

/// FR-081-08：`-p` 也採用 Claude Code 格式；沒有單價的模型仍用預設價，不套用 `multiplier`。
#[test]
fn claude_code_format_is_used() {
    let usage = ModelUsage { input_tokens: M, ..Default::default() };
    let row = json!({"input": 2.4, "output": 12, "cacheRead": 0.24, "cacheWrite5m": 3, "cacheWrite1h": 4.8});
    let rates = pricing(json!({"multiplier": 0.5, "overrides": {"claude-sonnet-4-6": row}}));
    assert_cost(run_cost_usd("claude-sonnet-4-6", &usage, &rates), 1.2, CostBasis::Managed);
    assert_cost(run_cost_usd("claude-opus-4-5", &usage, &rates), 2.5, CostBasis::Managed);
    assert_cost(run_cost_usd("some-unknown-model", &usage, &rates), 4.0, CostBasis::Unknown);
}
