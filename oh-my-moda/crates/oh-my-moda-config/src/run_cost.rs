//! `-p` 的花費計算（REQ-034 FR-034-02）。
//!
//! 與 [`crate::price_table::model_cost`]（`/usage`、狀態列）有兩點不同：不乘 data residency 1.1，
//! 以及沒有單價的模型改用預設價，讓花費上限對任何模型都有作用。

use crate::model_pricing::ModelPricing;
use crate::price_table::{effective_price, list_cost_usd, ModelPrice, ModelUsage};

/// 單價的來源；[`CostBasis::as_str`] 是結果物件 `costBasis` 的值。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CostBasis {
    /// 內建價格表。
    List,
    /// managed settings 的 `modelPricing`。
    Managed,
    /// 沒有這個模型的單價，以預設價計算。
    Unknown,
}

impl CostBasis {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::List => "list",
            Self::Managed => "managed",
            Self::Unknown => "unknown",
        }
    }
}

/// 與 Claude Code 對未知模型使用的單價相同（REQ-034 B12）。
fn default_price() -> ModelPrice {
    ModelPrice {
        input_per_million: 4.0,
        output_per_million: 20.0,
        cache_read_per_million: 0.20,
        cache_write_per_million: 5.0,
        cache_write_1h_per_million: 8.0,
        long_prompt: None,
    }
}

/// 單一模型的花費（USD）與單價來源。
pub fn run_cost_usd(model: &str, usage: &ModelUsage, pricing: &ModelPricing) -> (f64, CostBasis) {
    match effective_price(model, pricing) {
        Some((price, factor, managed)) => {
            let basis = if managed { CostBasis::Managed } else { CostBasis::List };
            (list_cost_usd(usage, &price) * factor, basis)
        }
        None => (list_cost_usd(usage, &default_price()), CostBasis::Unknown),
    }
}

#[cfg(test)]
mod tests;
