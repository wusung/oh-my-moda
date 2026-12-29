//! `-p` 執行期間的花費統計與 `--max-budget-usd` 上限（REQ-034）。
//!
//! 主代理、子代理與自動壓縮都在同一個行程內送出請求，因此統計是整個行程共用的一份。
//! 只有 [`configure`] 呼叫過（`-p`）才統計；互動模式不統計，也不受上限影響（FR-034-08）。
//!
//! 檢查的時點：送出請求之前、收到主請求的回應之後、執行工具的前後。達到上限時以 [`BudgetExceeded`]
//! 結束迴圈，由 `-p` 的輸出端轉成結果。

use crate::request_cost::request_usage;
use oh_my_moda_config::model_pricing::{self, ModelPricing};
use oh_my_moda_config::price_table::ModelUsage;
use oh_my_moda_config::run_cost::{run_cost_usd, CostBasis};
use oh_my_moda_model::traits::Usage;
use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

/// 尚未執行的工具呼叫在會話紀錄中的結果。
pub(crate) const NOT_EXECUTED: &str = "This tool call was not executed: the run reached its --max-budget-usd limit.";

/// 執行中（例如子代理達到上限）或排在其後的工具呼叫在會話紀錄中的結果。
pub(crate) const STOPPED: &str = "The run reached its --max-budget-usd limit before this tool call finished; it may have taken partial effect or not run at all. Check the current state before retrying.";

/// `--max-budget-usd` 的值。
#[derive(Debug, Clone, PartialEq)]
pub struct Limit {
    pub usd: f64,
    /// 使用者輸入的原字串，用於訊息。
    pub text: String,
}

/// 花費達到上限；`amount` 為使用者輸入的原字串。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BudgetExceeded {
    pub amount: String,
}

impl std::fmt::Display for BudgetExceeded {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Reached maximum budget (${})", self.amount)
    }
}

impl std::error::Error for BudgetExceeded {}

/// 一個模型在本次執行的花費。
#[derive(Debug, Clone, PartialEq)]
pub struct ModelSpend {
    pub model: String,
    pub cost_usd: f64,
    pub basis: CostBasis,
}

#[derive(Debug, Default)]
struct Spend {
    limit: Option<Limit>,
    pricing: ModelPricing,
    models: BTreeMap<String, ModelUsage>,
}

impl Spend {
    fn record(&mut self, model: &str, usage: &Usage) {
        if usage.has_tokens() {
            self.models.entry(model.to_string()).or_default().add_request(&request_usage(usage));
        }
    }

    fn models(&self) -> Vec<ModelSpend> {
        let spend = |(model, usage): (&String, &ModelUsage)| {
            let (cost_usd, basis) = run_cost_usd(model, usage, &self.pricing);
            ModelSpend { model: model.clone(), cost_usd, basis }
        };
        self.models.iter().map(spend).collect()
    }

    fn check(&self) -> Result<(), BudgetExceeded> {
        let Some(limit) = &self.limit else { return Ok(()) };
        let spent: f64 = self.models().iter().map(|m| m.cost_usd).sum();
        if spent >= limit.usd { Err(BudgetExceeded { amount: limit.text.clone() }) } else { Ok(()) }
    }
}

/// `None`：不是 `-p`，不統計。
static RUN: Mutex<Option<Spend>> = Mutex::new(None);

fn run() -> MutexGuard<'static, Option<Spend>> {
    RUN.lock().unwrap_or_else(PoisonError::into_inner)
}

/// `-p` 進入點呼叫一次，在送出任何請求之前。
pub fn configure(limit: Option<Limit>) {
    let (pricing, _warnings) = model_pricing::load_managed();
    *run() = Some(Spend { limit, pricing, models: BTreeMap::new() });
}

/// 計入一次回應的用量；端點沒有回報時不計。
pub(crate) fn record(model: &str, usage: Option<&Usage>) {
    if let (Some(spend), Some(usage)) = (run().as_mut(), usage) {
        spend.record(model, usage);
    }
}

/// 累計花費達到上限時回傳錯誤。
pub(crate) fn check() -> Result<(), BudgetExceeded> {
    run().as_ref().map_or(Ok(()), Spend::check)
}

/// 本次執行各模型的花費，依名稱排序。
pub fn models() -> Vec<ModelSpend> {
    run().as_ref().map_or_else(Vec::new, Spend::models)
}

#[cfg(test)]
mod tests;
