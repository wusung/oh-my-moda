//! `-p` 執行期間的花費統計與 `--max-budget-usd` 上限（REQ-034）。
//!
//! 主代理、子代理與自動壓縮都在同一個行程內送出請求，因此統計是整個行程共用的一份。
//! 只有 [`configure`] 呼叫過（`-p`）才統計；互動模式不統計，也不受上限影響（FR-034-08）。
//! 每次請求的用量另寫入會話紀錄檔，互動模式也寫；接回會話時計入總額，不計入上限（FR-034-07）。
//!
//! 檢查的時點：送出請求之前、收到主請求的回應之後、執行工具的前後。達到上限時以 [`BudgetExceeded`]
//! 結束迴圈，由 `-p` 的輸出端轉成結果。

use crate::history::request_usage::SessionUsage;
use crate::history::HistoryRecorder;
use crate::request_cost::request_usage;
use oh_my_moda_config::credentials::DEFAULT_PROVIDER;
use oh_my_moda_config::model_pricing::{self, ModelPricing};
use oh_my_moda_config::price_table::effective_price;
use oh_my_moda_config::run_cost::{run_cost_usd, CostBasis};
use oh_my_moda_config::settings::{resolve_provider, Settings};
use oh_my_moda_model::traits::Usage;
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

/// 一個模型的花費。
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
    /// 本次執行；上限只看這一份。
    run: SessionUsage,
    /// 整段會話，含接回之前的執行。
    session: SessionUsage,
}

impl Spend {
    fn record(&mut self, model: &str, usage: &Usage) {
        if usage.has_tokens() {
            for total in [&mut self.run, &mut self.session] {
                total.entry(model.to_string()).or_default().add_request(&request_usage(usage));
            }
        }
    }

    /// 帶入會話先前的花費。
    fn carry(&mut self, earlier: SessionUsage) {
        self.session = earlier;
    }

    fn models(&self) -> Vec<ModelSpend> {
        self.price(&self.session)
    }

    fn price(&self, usage: &SessionUsage) -> Vec<ModelSpend> {
        let spend = |(model, usage)| {
            let model: &String = model;
            let (cost_usd, basis) = run_cost_usd(model, usage, &self.pricing);
            ModelSpend { model: model.clone(), cost_usd, basis }
        };
        usage.iter().map(spend).collect()
    }

    fn check(&self) -> Result<(), BudgetExceeded> {
        let Some(limit) = &self.limit else { return Ok(()) };
        let spent: f64 = self.price(&self.run).iter().map(|m| m.cost_usd).sum();
        if spent >= limit.usd { Err(BudgetExceeded { amount: limit.text.clone() }) } else { Ok(()) }
    }
}

/// `None`：不是 `-p`，不統計。
static RUN: Mutex<Option<Spend>> = Mutex::new(None);

/// 目前會話的紀錄檔；`None`：沒有會話，或會話不保存。
static SESSION: Mutex<Option<HistoryRecorder>> = Mutex::new(None);

fn lock<T>(shared: &'static Mutex<T>) -> MutexGuard<'static, T> {
    shared.lock().unwrap_or_else(PoisonError::into_inner)
}

fn run() -> MutexGuard<'static, Option<Spend>> {
    lock(&RUN)
}

/// `-p` 進入點呼叫一次，在送出任何請求之前。
pub fn configure(limit: Option<Limit>) {
    let (pricing, warnings) = model_pricing::load_managed();
    model_pricing::print_warnings(&warnings);
    *run() = Some(Spend { limit, pricing, ..Default::default() });
}

/// 載入設定後呼叫：將 `providers` / `providers_disabled` 中的自訂供應商寫入花費表。
pub fn set_providers(settings: &Settings) {
    let (pricing, _warnings) = model_pricing::load_managed();
    if let Some(spend) = run().as_mut() {
        spend.pricing = pricing.with_providers(settings);
    }
}

/// 有設定上限、且 `model` 屬於自訂供應商且無單價時，於 stderr 印 `--max-budget-usd`
/// 的預估價警告。
pub fn warn_unpriced(settings: &Settings, model: &str) {
    let limit_set = run().as_ref().map_or(false, |s| s.limit.is_some());
    if !limit_set {
        return;
    }
    let is_custom = resolve_provider(settings, model)
        .map(|r| r.provider != DEFAULT_PROVIDER)
        .unwrap_or(false);
    if !is_custom {
        return;
    }
    let pricing = run().as_ref().map_or(ModelPricing::default(), |s| s.pricing.clone());
    if effective_price(model, &pricing).is_some() {
        return;
    }
    eprintln!(
        "warning: no price is configured for '{model}'; --max-budget-usd uses an estimated default price"
    );
}

/// 開始或切換會話時呼叫：之後的用量寫入 `recorder`；`earlier` 是這段會話先前的用量。
pub fn bind_session(recorder: Option<HistoryRecorder>, earlier: SessionUsage) {
    *lock(&SESSION) = recorder;
    if let Some(spend) = run().as_mut() {
        spend.carry(earlier);
    }
}

/// 計入一次回應的用量；端點沒有回報時不計。
pub(crate) fn record(model: &str, usage: Option<&Usage>) {
    let Some(usage) = usage.filter(|usage| usage.has_tokens()) else { return };
    if let Some(spend) = run().as_mut() {
        spend.record(model, usage);
    }
    if let Some(recorder) = lock(&SESSION).as_ref() {
        recorder.record_request_usage(model, usage);
    }
}

/// 記錄一次 Edit/Write 的增刪行數到會話紀錄檔（`-p` 與子代理皆計入）。
pub(crate) fn record_lines(added: u64, removed: u64) {
    if let Some(recorder) = lock(&SESSION).as_ref() {
        recorder.record_line_changes(added, removed);
    }
}

/// 累計花費達到上限時回傳錯誤。
pub(crate) fn check() -> Result<(), BudgetExceeded> {
    run().as_ref().map_or(Ok(()), Spend::check)
}

/// 整段會話各模型的花費（含接回之前的執行），依名稱排序。
pub fn models() -> Vec<ModelSpend> {
    run().as_ref().map_or_else(Vec::new, Spend::models)
}

#[cfg(test)]
mod tests;
