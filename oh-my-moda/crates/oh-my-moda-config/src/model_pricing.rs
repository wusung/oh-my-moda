//! managed settings `modelPricing`（REQ-081 FR-081-02）：組織自訂的模型費率。
//!
//! 只讀 managed settings 層（位置見 [`crate::managed_path`]）；使用者／專案層的 `modelPricing` 不生效。
//!
//! 接受的格式：
//! - `"modelPricing": 0.5` —— 所有模型套用 list price × 0.5。
//! - `"modelPricing": {"<model>": 0.5, "*": 0.8}` —— 各模型倍率，`*` 為其餘模型。
//! - `"modelPricing": {"<model>": {"input": 3, "output": 15, "cacheRead": 0.3, "cacheWrite": 3.75}}`
//!   —— 每 1M tokens 的 USD 費率（未列欄位視為 0）。

use serde_json::Value;
use std::collections::BTreeSet;
use std::collections::HashMap;
use std::path::Path;

use crate::credentials::DEFAULT_PROVIDER;
use crate::settings::Settings;

/// 每 1M tokens 的 USD 費率。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Rates {
    pub input: f64,
    pub output: f64,
    pub cache_read: f64,
    pub cache_write: f64,
}

/// 單一模型的組織費率：list price 倍率或絕對費率。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PriceRule {
    Multiplier(f64),
    Rates(Rates),
}

/// 解析後的 `modelPricing`（`configured == false` 表示未設定，用 list price）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ModelPricing {
    pub configured: bool,
    pub(crate) rules: HashMap<String, PriceRule>,
    pub(crate) fallback: Option<PriceRule>,
    /// 自訂供應商 id 的集合（`providers` / `providers_disabled` 中 `moda` 以外的 id）。
    pub(crate) custom_providers: BTreeSet<String>,
}

impl ModelPricing {
    /// 查詢模型的組織費率；無對應規則時回傳 `*` 規則（皆無則 `None`）。
    pub fn rule_for(&self, model: &str) -> Option<PriceRule> {
        self.rules.get(model).copied().or(self.fallback)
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

    /// 從 `modelPricing` 的 JSON 值解析；格式錯誤的項目略過並回報警告。
    pub fn from_value(value: &Value) -> (Self, Vec<String>) {
        let mut warnings = Vec::new();
        let mut out = ModelPricing {
            configured: true,
            ..Default::default()
        };
        match value {
            Value::Number(n) => match positive(n.as_f64()) {
                Some(f) => out.fallback = Some(PriceRule::Multiplier(f)),
                None => {
                    warnings.push("modelPricing 倍率必須為非負數，已忽略".to_string());
                    out.configured = false;
                }
            },
            Value::Object(map) => {
                for (model, v) in map {
                    match parse_rule(v) {
                        Some(rule) if model == "*" => out.fallback = Some(rule),
                        Some(rule) => {
                            out.rules.insert(model.clone(), rule);
                        }
                        None => warnings.push(format!("modelPricing.{model} 格式錯誤，已忽略")),
                    }
                }
                out.configured = !out.rules.is_empty() || out.fallback.is_some();
            }
            _ => {
                warnings.push("modelPricing 必須為數字或物件，已忽略".to_string());
                out.configured = false;
            }
        }
        (out, warnings)
    }
}

fn positive(f: Option<f64>) -> Option<f64> {
    f.filter(|v| v.is_finite() && *v >= 0.0)
}

fn parse_rule(v: &Value) -> Option<PriceRule> {
    match v {
        Value::Number(n) => positive(n.as_f64()).map(PriceRule::Multiplier),
        Value::Object(o) => {
            let field = |keys: &[&str]| -> Option<f64> {
                keys.iter()
                    .find_map(|k| o.get(*k))
                    .map_or(Some(0.0), |x| positive(x.as_f64()))
            };
            Some(PriceRule::Rates(Rates {
                input: field(&["input", "inputPerMillion"])?,
                output: field(&["output", "outputPerMillion"])?,
                cache_read: field(&["cacheRead", "cacheReadPerMillion"])?,
                cache_write: field(&["cacheWrite", "cacheWritePerMillion"])?,
            }))
        }
        _ => None,
    }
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

#[cfg(test)]
mod tests;
