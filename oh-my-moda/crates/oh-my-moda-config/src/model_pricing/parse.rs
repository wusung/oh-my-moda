//! `modelPricing` 兩種格式的解析（REQ-081 FR-081-08～10）。
//!
//! 警告的格式為 `<鍵的路徑>：<原因>`，不含設定的值。

use super::{ModelPricing, Override, PriceRule, Rates};
use crate::price_table::{table_key, LONG_PROMPT_TOKENS};
use serde_json::{Map, Value};

const KEYS: [&str; 5] = ["input", "output", "cacheRead", "cacheWrite5m", "cacheWrite1h"];
/// 填入 `cacheWrite5m`、`cacheWrite1h` 中沒有寫的那一個。
const CACHE_WRITE: &str = "cacheWrite";
const LONG_PROMPT: &str = "longPrompt";
const ABOVE: &str = "abovePromptTokens";
/// 只有內建分級的模型可以寫 `longPrompt`。
const LONG_PROMPT_MODEL: &str = "claude-haiku-5-5";
const MAX_MULTIPLIER: f64 = 10.0;
const MAX_RATE: f64 = 10_000.0;

type Object = Map<String, Value>;

pub(super) fn parse(value: &Value) -> (ModelPricing, Vec<String>) {
    let mut out = ModelPricing::default();
    let mut warnings = Vec::new();
    match value {
        Value::Object(map) if map.contains_key("multiplier") || map.contains_key("overrides") => {
            claude_code(map, &mut out, &mut warnings);
        }
        Value::Object(map) => {
            for (model, value) in map {
                match rule(&format!("modelPricing.{model}"), value, &mut warnings) {
                    Some(rule) if model == "*" => out.fallback = Some(rule),
                    Some(rule) => {
                        out.rules.insert(model.clone(), rule);
                    }
                    None => {}
                }
            }
        }
        Value::Number(_) => out.fallback = rule("modelPricing", value, &mut warnings),
        _ => warnings.push("modelPricing：必須是數字或物件，已忽略".to_string()),
    }
    out.configured = out.multiplier.is_some() || out.fallback.is_some() || !out.rules.is_empty() || !out.overrides.is_empty();
    (out, warnings)
}

/// 0 以上、不超過 `max` 的數字。
fn number(value: &Value, max: f64) -> Option<f64> {
    value.as_f64().filter(|n| (0.0..=max).contains(n))
}

/// 既有格式的一個模型：倍率，或沒寫的項目以 0 計的費率。
fn rule(path: &str, value: &Value, warnings: &mut Vec<String>) -> Option<PriceRule> {
    let Value::Object(map) = value else {
        let multiplier = number(value, f64::MAX);
        if multiplier.is_none() {
            warnings.push(format!("{path}：必須是 0 以上的倍率或費率物件，已忽略"));
        }
        return multiplier.map(PriceRule::Multiplier);
    };
    // 既有格式另接受 `…PerMillion` 別名；兩者都寫時以沒有後綴的為準。
    let alias = |key: &str| format!("{key}PerMillion");
    let known: Vec<String> = KEYS[..3].iter().chain(&[CACHE_WRITE]).flat_map(|key| [key.to_string(), alias(key)]).chain(KEYS[3..].iter().map(|key| key.to_string())).collect();
    unknown_keys(path, map, |key| known.iter().any(|k| k == key), warnings);
    let rates = match read_rates(|key| map.get(key).or_else(|| map.get(&alias(key))), f64::MAX) {
        Ok(rates) => rates,
        Err(key) => {
            warnings.push(format!("{path}.{key}：必須是 0 以上的數字，已忽略這個模型的費率"));
            return None;
        }
    };
    if let Some(missing) = missing(&rates) {
        warnings.push(format!("{path}：沒有設定 {missing}，以 0 計"));
    }
    Some(PriceRule::Rates(to_rates(rates.map(|rate| rate.unwrap_or(0.0)))))
}

fn claude_code(map: &Object, out: &mut ModelPricing, warnings: &mut Vec<String>) {
    unknown_keys("modelPricing", map, |key| key == "multiplier" || key == "overrides", warnings);
    if let Some(value) = map.get("multiplier") {
        out.multiplier = number(value, MAX_MULTIPLIER).filter(|n| *n > 0.0);
        if out.multiplier.is_none() {
            warnings.push(format!("modelPricing.multiplier：必須大於 0 且不超過 {MAX_MULTIPLIER}，已忽略"));
        }
    }
    match map.get("overrides") {
        None => {}
        Some(Value::Object(rows)) => {
            for (model, value) in rows {
                if let Some(row) = override_row(model, value, warnings) {
                    out.overrides.insert(model.clone(), row);
                }
            }
        }
        Some(_) => warnings.push("modelPricing.overrides：必須是物件，已忽略".to_string()),
    }
}

/// `overrides` 的一列；五項費率缺一不可。`longPrompt` 無效時只捨棄 `longPrompt`。
fn override_row(model: &str, value: &Value, warnings: &mut Vec<String>) -> Option<Override> {
    let path = format!("modelPricing.overrides.{model}");
    let tiered = table_key(model) == LONG_PROMPT_MODEL;
    let rates = complete_rates(&path, value, |key| tiered && key == LONG_PROMPT, warnings)?;
    let long_prompt = value.get(LONG_PROMPT).filter(|_| tiered).and_then(|long| {
        let path = format!("{path}.{LONG_PROMPT}");
        let rates = complete_rates(&path, long, |key| key == ABOVE, warnings)?;
        if long.get(ABOVE).and_then(Value::as_u64) != Some(LONG_PROMPT_TOKENS) {
            warnings.push(format!("{path}.{ABOVE}：必須是 {LONG_PROMPT_TOKENS}，已忽略 {LONG_PROMPT}"));
            return None;
        }
        Some(rates)
    });
    Some(Override { rates, long_prompt })
}

/// 五項都有且有效的費率，否則警告並回傳 `None`。`extra` 為這個物件另外接受的鍵。
fn complete_rates(path: &str, value: &Value, extra: impl Fn(&str) -> bool, warnings: &mut Vec<String>) -> Option<Rates> {
    let Value::Object(map) = value else {
        warnings.push(format!("{path}：必須是費率物件，已忽略"));
        return None;
    };
    unknown_keys(path, map, |key| KEYS.contains(&key) || key == CACHE_WRITE || extra(key), warnings);
    match read_rates(|key| map.get(key), MAX_RATE) {
        Err(key) => {
            warnings.push(format!("{path}.{key}：必須是 0 到 {MAX_RATE} 的數字，已忽略 {path}"));
            None
        }
        Ok(rates) => match missing(&rates) {
            Some(missing) => {
                warnings.push(format!("{path}：缺少 {missing}，已忽略"));
                None
            }
            None => Some(to_rates(rates.map(Option::unwrap_or_default))),
        },
    }
}

/// 依 [`KEYS`] 的順序讀出五項費率，沒有寫的為 `None`。任何一項寫了但無效時回傳該鍵。
fn read_rates<'a>(get: impl Fn(&str) -> Option<&'a Value>, max: f64) -> Result<[Option<f64>; 5], &'static str> {
    let read = |key: &'static str| get(key).map(|value| number(value, max).ok_or(key)).transpose();
    let write = read(CACHE_WRITE)?;
    let [input, output, cache_read, write_5m, write_1h] = KEYS;
    Ok([read(input)?, read(output)?, read(cache_read)?, read(write_5m)?.or(write), read(write_1h)?.or(write)])
}

fn missing(rates: &[Option<f64>; 5]) -> Option<String> {
    let names: Vec<&str> = KEYS.iter().zip(rates).filter(|(_, rate)| rate.is_none()).map(|(key, _)| *key).collect();
    (!names.is_empty()).then(|| names.join("、"))
}

fn to_rates([input, output, cache_read, cache_write_5m, cache_write_1h]: [f64; 5]) -> Rates {
    Rates { input, output, cache_read, cache_write_5m, cache_write_1h }
}

fn unknown_keys(path: &str, map: &Object, known: impl Fn(&str) -> bool, warnings: &mut Vec<String>) {
    for key in map.keys().filter(|key| !known(key)) {
        warnings.push(format!("{path}.{key}：無法辨識，已忽略"));
    }
}
