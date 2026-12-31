//! managed settings `modelPricing`（REQ-081 FR-081-02、08～10）：組織自訂的模型費率。只讀 managed 層。
//!
//! 接受兩種格式。物件含 `multiplier` 或 `overrides` 時以 Claude Code 格式解析，否則以 ommd 既有格式解析：
//! - 既有：`0.5`（所有模型的倍率），或 `{"<模型>": 倍率或費率, "*": …}`。
//! - Claude Code：`{"multiplier": 0.85, "overrides": {"<模型>": {"input": …, "output": …, "cacheRead": …,
//!   "cacheWrite5m": …, "cacheWrite1h": …}}}`。`multiplier` 套用在所有算出的費用。
//!
//! 費率為每 1M tokens 的美元。無效或無法辨識的內容忽略並警告，其餘照用。

mod parse;

use crate::credentials::DEFAULT_PROVIDER;
use crate::price_table::{model_price, table_key};
use crate::settings::Settings;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::Path;
use std::sync::Once;

/// 每 1M tokens 的 USD 費率。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Rates {
    pub input: f64,
    pub output: f64,
    pub cache_read: f64,
    /// 保留 5 分鐘的快取寫入。
    pub cache_write_5m: f64,
    /// 保留 1 小時的快取寫入。
    pub cache_write_1h: f64,
}

/// 既有格式中單一模型的費率：list price 倍率或絕對費率。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PriceRule {
    Multiplier(f64),
    Rates(Rates),
}

/// Claude Code 格式 `overrides` 的一列。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Override {
    pub(crate) rates: Rates,
    /// 長提示請求的費率；`None` 代表不分級。
    pub(crate) long_prompt: Option<Rates>,
}

/// 解析後的 `modelPricing`（`configured == false` 表示未設定，用 list price）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ModelPricing {
    pub configured: bool,
    /// Claude Code 格式的 `multiplier`。
    pub(crate) multiplier: Option<f64>,
    /// Claude Code 格式的 `overrides`。
    pub(crate) overrides: BTreeMap<String, Override>,
    pub(crate) rules: HashMap<String, PriceRule>,
    pub(crate) fallback: Option<PriceRule>,
    /// 自訂供應商 id 的集合（`providers` / `providers_disabled` 中 `moda` 以外的 id）。
    pub(crate) custom_providers: BTreeSet<String>,
}

impl ModelPricing {
    /// 查詢既有格式的費率；無對應規則時回傳 `*` 規則（皆無則 `None`）。
    pub fn rule_for(&self, model: &str) -> Option<PriceRule> {
        self.rules.get(model).copied().or(self.fallback)
    }

    /// 模型適用的 `overrides` 列。名稱完全相同者優先；鍵是內建模型的 ID 時，
    /// 也適用該模型帶日期與雲端供應商的 ID。自訂供應商的模型只比對完全相同的名稱。
    pub(crate) fn override_for(&self, model: &str) -> Option<&Override> {
        let exact = self.overrides.get(model);
        if exact.is_some() || self.is_custom(model) || model_price(model).is_none() {
            return exact;
        }
        let key = table_key(model);
        self.overrides.iter().find(|(id, _)| is_builtin_id(id) && table_key(id) == key).map(|(_, row)| row)
    }

    /// 是否為自訂供應商的模型（`<供應商>/<模型>`）。
    pub(crate) fn is_custom(&self, model: &str) -> bool {
        model.split_once('/').is_some_and(|(provider, _)| self.custom_providers.contains(provider))
    }

    /// 依 settings 的 `providers` / `providers_disabled` 填入自訂供應商集合。
    pub fn with_providers(mut self, settings: &Settings) -> Self {
        self.custom_providers = settings
            .providers
            .keys()
            .chain(settings.providers_disabled.keys())
            .filter(|id| *id != DEFAULT_PROVIDER)
            .cloned()
            .collect();
        self
    }

    /// 從 `modelPricing` 的 JSON 值解析；無效的項目略過並回報警告。
    pub fn from_value(value: &Value) -> (Self, Vec<String>) {
        parse::parse(value)
    }
}

/// 內建模型的 ID 本身，不含日期、供應商等前後綴。版號寫 `4.6` 或 `4-6` 都算。
fn is_builtin_id(id: &str) -> bool {
    model_price(id).is_some() && id.to_ascii_lowercase().replace('.', "-") == table_key(id)
}

/// 從指定 managed settings 檔讀 `modelPricing`（檔案不存在／無此鍵 → 未設定）。
pub fn load_from_path(path: &Path) -> (ModelPricing, Vec<String>) {
    let Ok(text) = crate::link_registry::read_to_string(path) else {
        return (ModelPricing::default(), Vec::new());
    };
    let parsed: Value = match serde_json::from_str(&text) {
        Ok(v) => v,
        Err(_) => match serde_yaml::from_str(&text) {
            Ok(v) => v,
            Err(_) => return (ModelPricing::default(), Vec::new()),
        },
    };
    match parsed.get("modelPricing") {
        Some(v) => ModelPricing::from_value(v),
        None => (ModelPricing::default(), Vec::new()),
    }
}

/// 讀取目前生效的 managed settings `modelPricing`。
pub fn load_managed() -> (ModelPricing, Vec<String>) {
    match crate::settings::resolve_managed_settings() {
        Some((_, path)) => load_from_path(&path),
        None => (ModelPricing::default(), Vec::new()),
    }
}

/// 把 [`load_managed`] 的警告印到 stderr；每個行程只印一次。
pub fn print_warnings(warnings: &[String]) {
    static PRINTED: Once = Once::new();
    if !warnings.is_empty() {
        PRINTED.call_once(|| warnings.iter().for_each(|w| eprintln!("ommd: warning: {w}")));
    }
}

#[cfg(test)]
mod tests;
