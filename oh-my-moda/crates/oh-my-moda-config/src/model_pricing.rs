//! managed settings `modelPricing`（REQ-081 FR-081-02）：組織自訂的模型費率。只讀 managed 層。
//!
//! 接受的格式（FR-081-08 / FR-081-09）：
//! - `\"modelPricing\": 0.5` —— 所有模型套用 list price × 0.5。（既有格式）
//! - `\"modelPricing\": {\"<model>\": 0.5, \"*\": 0.8}` —— 各模型倍率，`*` 為其餘模型。（既有格式）
//! - `\"modelPricing\": {\"<model>\": {\"input\": 3, \"output\": 15, \"cacheRead\": 0.3, \"cacheWrite\": 3.75}}`
//!   —— 每 1M tokens 的 USD 費率（未列欄位視為 0）。`cacheWrite` 舊鍵填入兩種寫入。（既有格式）
//! - `\"modelPricing\": {\"multiplier\": 0.85, \"overrides\": {\"<模型>\": {\"input\": …, \"output\": …,
//!   \"cacheRead\": …, \"cacheWrite5m\": …, \"cacheWrite1h\": …}}}` —— Claude Code 格式（FR-081-08）。
//!   `multiplier` 為全域倍率，套用於所有算出的費用（含 `overrides` 單價）；`overrides` 每個模型
//!   須有 `input`、`output`、`cacheRead`、`cacheWrite5m`、`cacheWrite1h` 五項，舊鍵 `cacheWrite`
//!   填入未寫的寫入欄位。
//!
//! 物件同時含 `multiplier` 或 `overrides` 時以 Claude Code 格式解析，否則以既有格式解析。
//! 無法辨識的內容皆警告並忽略；警告寫到 stderr，`-p` 的 stdout 不受影響。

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
    /// 保留 5 分鐘的快取寫入。
    pub cache_write_5m: f64,
    /// 保留 1 小時的快取寫入。
    pub cache_write_1h: f64,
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
    /// Claude Code 格式的全域倍率（`multiplier`），套用於所有算出的費用。
    pub multiplier: Option<f64>,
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
                if map.contains_key("multiplier") || map.contains_key("overrides") {
                    parse_cc_format(map, &mut out, &mut warnings);
                } else {
                    for (model, v) in map {
                        match parse_rule(v) {
                            Some(rule) if model == "*" => out.fallback = Some(rule),
                            Some(rule) => {
                                out.rules.insert(model.clone(), rule);
                            }
                            None => warnings.push(format!("modelPricing.{model} 格式錯誤，已忽略")),
                        }
                    }
                }
                out.configured = !out.rules.is_empty() || out.fallback.is_some() || out.multiplier.is_some();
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

/// 解析既有格式的單一模型費率：倍率數字或費率物件（`…PerMillion` 別名皆可）。
fn parse_rule(v: &Value) -> Option<PriceRule> {
    match v {
        Value::Number(n) => positive(n.as_f64()).map(PriceRule::Multiplier),
        Value::Object(o) => {
            let present = |keys: &[&str]| -> Option<&Value> {
                keys.iter().find_map(|k| o.get(*k))
            };
            // 欠缺鍵視為 0；鍵存在但值無效則整項視為格式錯誤。
            let num = |keys: &[&str]| -> Option<f64> {
                match present(keys) {
                    None => Some(0.0),
                    Some(x) => positive(x.as_f64()),
                }
            };
            let input = num(&["input", "inputPerMillion"])?;
            let output = num(&["output", "outputPerMillion"])?;
            let cache_read = num(&["cacheRead", "cacheReadPerMillion"])?;
            let cache_write = num(&["cacheWrite", "cacheWritePerMillion"]);
            let cache_write_5m = match present(&["cacheWrite5m"]) {
                None => cache_write.unwrap_or(0.0),
                Some(x) => positive(x.as_f64()).unwrap_or(0.0),
            };
            let cache_write_1h = match present(&["cacheWrite1h"]) {
                None => cache_write.unwrap_or(0.0),
                Some(x) => positive(x.as_f64()).unwrap_or(0.0),
            };
            Some(PriceRule::Rates(Rates {
                input,
                output,
                cache_read,
                cache_write_5m,
                cache_write_1h,
            }))
        }
        _ => None,
    }
}

/// 解析 Claude Code 格式：`{"multiplier": …, "overrides": {<模型>: …}}`。
fn parse_cc_format(map: &serde_json::Map<String, Value>, out: &mut ModelPricing, warnings: &mut Vec<String>) {
    // multiplier：大於 0、不超過 10，否則警告並忽略（overrides 仍生效）。
    if let Some(mult) = map.get("multiplier") {
        let valid = mult.as_f64().map_or(false, |f| f.is_finite() && f > 0.0 && f <= 10.0);
        if valid {
            out.multiplier = mult.as_f64();
        } else {
            warnings.push("modelPricing.multiplier 必須大於 0 且不超過 10，已忽略".to_string());
        }
    }
    // overrides：每個模型須有 input、output、cacheRead、cacheWrite5m、cacheWrite1h；
    // 舊鍵 cacheWrite 填入未寫的寫入欄位；缺項的列捨棄並警告，其餘列照用。
    if let Some(overrides) = map.get("overrides") {
        if let Value::Object(om) = overrides {
            for (model, v) in om {
                match parse_override(v) {
                    Some(rates) => {
                        out.rules.insert(model.clone(), PriceRule::Rates(rates));
                    }
                    None => warnings.push(format!("modelPricing.overrides.{model} 缺少必要費率，已忽略")),
                }
            }
        } else {
            warnings.push("modelPricing.overrides 必須為物件，已忽略".to_string());
        }
    }
    // 其餘鍵（含 mis-typed 鍵、longPrompt、既有格式的模型鍵）皆警告並忽略。
    for key in map.keys() {
        if key != "multiplier" && key != "overrides" {
            warnings.push(format!("modelPricing.{key} 無法辨識，已忽略"));
        }
    }
}

/// 解析 Claude Code `overrides` 中單一模型的絕對費率。五項皆必須；`cacheWrite` 舊鍵填入未寫的寫入欄位。
fn parse_override(v: &Value) -> Option<Rates> {
    let o = v.as_object()?;
    let present = |keys: &[&str]| -> Option<&Value> {
        keys.iter().find_map(|k| o.get(*k))
    };
    let req = |keys: &[&str]| -> Option<f64> {
        present(keys).and_then(|x| positive(x.as_f64()))
    };
    let input = req(&["input", "inputPerMillion"])?;
    let output = req(&["output", "outputPerMillion"])?;
    let cache_read = req(&["cacheRead", "cacheReadPerMillion"])?;
    let cache_write = req(&["cacheWrite", "cacheWritePerMillion"]);
    let cache_write_5m = present(&["cacheWrite5m"])
        .and_then(|x| positive(x.as_f64()))
        .or(cache_write)?;
    let cache_write_1h = present(&["cacheWrite1h"])
        .and_then(|x| positive(x.as_f64()))
        .or(cache_write)?;
    let in_range = |f: f64| f.is_finite() && f >= 0.0 && f <= 10000.0;
    if ![input, output, cache_read, cache_write_5m, cache_write_1h]
        .iter()
        .all(|f| in_range(*f))
    {
        return None;
    }
    Some(Rates {
        input,
        output,
        cache_read,
        cache_write_5m,
        cache_write_1h,
    })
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
