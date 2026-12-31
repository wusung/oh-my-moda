//! 只測 `Spend`：行程共用的 `RUN` 會影響同時執行的其他測試，由 cli 整合測試涵蓋。

use super::*;
use oh_my_moda_config::price_table::ModelUsage;

fn usage(output_tokens: u64) -> Usage {
    Usage { output_tokens, ..Default::default() }
}

fn spend(limit: Option<f64>) -> Spend {
    let limit = limit.map(|usd| Limit { usd, text: "0.0100".to_string() });
    Spend { limit, ..Default::default() }
}

/// 未知模型 output 每 1M 為 20 美元：500 tokens 是 0.01 美元。
#[test]
fn reaches_the_limit_at_the_exact_amount() {
    let mut run = spend(Some(0.01));
    assert_eq!(run.check(), Ok(()));
    run.record("moda", &usage(499));
    assert_eq!(run.check(), Ok(()));
    run.record("moda", &usage(1));
    let exceeded = run.check().unwrap_err();
    assert_eq!(exceeded.to_string(), "Reached maximum budget ($0.0100)");
}

#[test]
fn adds_up_all_models() {
    let mut run = spend(Some(0.01));
    run.record("moda", &usage(300));
    assert_eq!(run.check(), Ok(()));
    run.record("claude-opus-5-6", &usage(300));
    assert!(run.check().is_err());
    let models = run.models();
    let rows: Vec<_> = models.iter().map(|m| (m.model.as_str(), m.basis)).collect();
    assert_eq!(rows, [("claude-opus-5-6", CostBasis::List), ("moda", CostBasis::Unknown)]);
    assert!(models.iter().all(|m| (m.cost_usd - 0.006).abs() < 1e-12), "{models:?}");
}

#[test]
fn without_a_limit_only_counts() {
    let mut run = spend(None);
    run.record("moda", &usage(1_000_000));
    assert_eq!(run.check(), Ok(()));
    assert_eq!(run.models()[0].cost_usd, 20.0);
}

/// 只有耗時的紀錄（端點沒有回報 token）不產生模型項目。
#[test]
fn ignores_usage_without_tokens() {
    let mut run = spend(Some(0.01));
    run.record("moda", &Usage { api_duration_ms: 5, ..Default::default() });
    assert!(run.models().is_empty());
}

/// 先前執行的花費計入總額，不計入本次的上限。
#[test]
fn earlier_spend_counts_toward_the_total_but_not_the_limit() {
    let mut run = spend(Some(0.01));
    let earlier = ModelUsage { output_tokens: 1_000_000, ..Default::default() };
    run.carry([("moda".to_string(), earlier)].into());
    run.record("moda", &usage(499));
    assert_eq!(run.check(), Ok(()));
    assert!((run.models()[0].cost_usd - 20.00998).abs() < 1e-9, "{:?}", run.models());
    run.record("moda", &usage(1));
    assert!(run.check().is_err());
}
