//! Model 定價與花費計算（供 `ommd usage` / `ommd cost` / `ommd stats` 與
//! statusLine payload 共用，library 可見）。
//!
//! 所有花費數字為本機估算（list price × data residency 1.1×，非帳單依據）。

use oh_my_moda_config::model_pricing::{ModelPricing, PriceRule};
use std::collections::HashMap;
use std::fmt::Write;

/// Data residency 費率（REQ-081 Session 區塊：1.1×）。
pub const DATA_RESIDENCY_FACTOR: f64 = 1.1;

/// 每 1M tokens 的 list price（USD）。
#[derive(Debug, Clone, Default)]
pub struct ModelPrice {
    pub input_per_million: f64,
    pub output_per_million: f64,
    pub cache_read_per_million: f64,
    pub cache_write_per_million: f64,
}

/// 單一模型的用量統計。
#[derive(Debug, Clone, Default)]
pub struct ModelUsage {
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub cache_read_tokens: u64,
    pub cache_write_tokens: u64,
}

/// 模型定價表（list price，僅供本機估算；非官方帳單）。
pub fn model_price_table() -> HashMap<String, ModelPrice> {
    let mut m = HashMap::new();
    m.insert(
        "claude-opus-4.5".to_string(),
        ModelPrice {
            input_per_million: 15.0,
            output_per_million: 75.0,
            cache_read_per_million: 1.5,
            cache_write_per_million: 3.75,
        },
    );
    m.insert(
        "claude-opus-4".to_string(),
        ModelPrice {
            input_per_million: 15.0,
            output_per_million: 75.0,
            cache_read_per_million: 1.5,
            cache_write_per_million: 3.75,
        },
    );
    m.insert(
        "claude-sonnet-4.5".to_string(),
        ModelPrice {
            input_per_million: 3.0,
            output_per_million: 15.0,
            cache_read_per_million: 0.3,
            cache_write_per_million: 1.5,
        },
    );
    m.insert(
        "claude-sonnet-4".to_string(),
        ModelPrice {
            input_per_million: 3.0,
            output_per_million: 15.0,
            cache_read_per_million: 0.3,
            cache_write_per_million: 1.5,
        },
    );
    m.insert(
        "claude-haiku-3.5".to_string(),
        ModelPrice {
            input_per_million: 0.8,
            output_per_million: 4.0,
            cache_read_per_million: 0.08,
            cache_write_per_million: 0.4,
        },
    );
    m.insert(
        "claude-haiku-3".to_string(),
        ModelPrice {
            input_per_million: 0.25,
            output_per_million: 1.25,
            cache_read_per_million: 0.03,
            cache_write_per_million: 0.03,
        },
    );
    m
}

/// 正規化模型名稱：小寫、去掉 provider 前綴（`anthropic/`）。
pub fn normalize_model(model: &str) -> String {
    let lower = model.trim().to_ascii_lowercase();
    lower.rsplit('/').next().unwrap_or(&lower).to_string()
}

/// 查詢模型 list price：先比對完整名稱（`.`／`-` 版號皆可），再依 opus／sonnet／haiku
/// 家族取最新一代；未知模型回傳 None。
pub fn model_price(model: &str) -> Option<ModelPrice> {
    let table = model_price_table();
    let norm = normalize_model(model);
    if let Some(p) = table.get(&norm) {
        return Some(p.clone());
    }
    let dotted = norm.replacen("-4-5", "-4.5", 1).replacen("-3-5", "-3.5", 1);
    if let Some(p) = table.get(&dotted) {
        return Some(p.clone());
    }
    let family = [("opus", "claude-opus-4.5"), ("sonnet", "claude-sonnet-4.5"), ("haiku", "claude-haiku-3.5")]
        .iter()
        .find(|(f, _)| norm.contains(f))?;
    table.get(family.1).cloned()
}

/// 計算單一模型的預估花費（USD）。
pub fn estimated_cost_usd(usage: &ModelUsage, price: ModelPrice, pricing_factor: f64) -> f64 {
    let mut cost = 0.0;
    cost += usage.input_tokens as f64 / 1_000_000.0 * price.input_per_million;
    cost += usage.output_tokens as f64 / 1_000_000.0 * price.output_per_million;
    cost += usage.cache_read_tokens as f64 / 1_000_000.0 * price.cache_read_per_million;
    cost += usage.cache_write_tokens as f64 / 1_000_000.0 * price.cache_write_per_million;
    cost * pricing_factor * DATA_RESIDENCY_FACTOR
}

/// 依 managed settings `modelPricing` 解析單一模型的花費：
/// 回傳 `(花費, 是否採用組織費率)`；無 list price 也無組織費率時回傳 `None`。
pub fn model_cost(model: &str, usage: &ModelUsage, pricing: &ModelPricing) -> Option<(f64, bool)> {
    let list = model_price(model);
    match pricing.rule_for(model) {
        Some(PriceRule::Multiplier(f)) => list.map(|p| (estimated_cost_usd(usage, p, f), true)),
        Some(PriceRule::Rates(r)) => {
            let p = ModelPrice {
                input_per_million: r.input,
                output_per_million: r.output,
                cache_read_per_million: r.cache_read,
                cache_write_per_million: r.cache_write,
            };
            Some((estimated_cost_usd(usage, p, 1.0), true))
        }
        None => list.map(|p| (estimated_cost_usd(usage, p, 1.0), false)),
    }
}

