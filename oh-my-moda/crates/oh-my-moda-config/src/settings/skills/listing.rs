//! 技能清單的長度上限（REQ-291 FR-291-07、08）：`skillListingMaxDescChars`、
//! `skillListingBudgetFraction` 與環境變數 `SLASH_COMMAND_TOOL_CHAR_BUDGET`。

use serde_json::{Map, Value};
use std::sync::Once;

const MAX_DESC_KEY: &str = "skillListingMaxDescChars";
const FRACTION_KEY: &str = "skillListingBudgetFraction";
/// 以固定字元數指定清單預算；優先於 `skillListingBudgetFraction`。
const BUDGET_ENV: &str = "SLASH_COMMAND_TOOL_CHAR_BUDGET";

const DEFAULT_MAX_DESC_CHARS: usize = 1536;
const DEFAULT_FRACTION: f64 = 0.01;
/// context window 未知時的預算。
const DEFAULT_BUDGET_CHARS: usize = 8000;
const CHARS_PER_TOKEN: f64 = 4.0;

/// `None`＝未設定，使用預設值。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct SkillListingSettings {
    max_desc_chars: Option<usize>,
    budget_fraction: Option<f64>,
}

impl SkillListingSettings {
    /// 無效值視為未設並記入 `failures`（由設定載入流程印出警告）。
    pub(in crate::settings) fn parse(obj: &Map<String, Value>, failures: &mut Vec<String>) -> Self {
        let mut read = |key: &str, rule: &str, valid: fn(&Value) -> bool| {
            let value = obj.get(key)?;
            if !valid(value) {
                failures.push(format!("{key}：{rule}"));
                return None;
            }
            Some(value)
        };
        let max_desc = read(MAX_DESC_KEY, "必須是正整數", |v| v.as_u64().is_some_and(|n| n > 0));
        let fraction = read(FRACTION_KEY, "必須大於 0 且不超過 1", |v| v.as_f64().is_some_and(|f| f > 0.0 && f <= 1.0));
        Self {
            max_desc_chars: max_desc.and_then(Value::as_u64).map(|n| usize::try_from(n).unwrap_or(usize::MAX)),
            budget_fraction: fraction.and_then(Value::as_f64),
        }
    }

    /// 以 `managed` 有設定的鍵覆蓋。
    pub(in crate::settings) fn overlay(&mut self, managed: &Self) {
        self.max_desc_chars = managed.max_desc_chars.or(self.max_desc_chars);
        self.budget_fraction = managed.budget_fraction.or(self.budget_fraction);
    }

    /// 單一技能描述的字元上限。
    pub fn max_desc_chars(&self) -> usize {
        self.max_desc_chars.unwrap_or(DEFAULT_MAX_DESC_CHARS)
    }

    /// 依模型 context window（token）換算整份清單的字元預算。
    pub fn budget_chars(&self, context_window: Option<u32>) -> usize {
        context_window.map_or(DEFAULT_BUDGET_CHARS, |window| {
            let fraction = self.budget_fraction.unwrap_or(DEFAULT_FRACTION);
            (f64::from(window) * fraction * CHARS_PER_TOKEN).round() as usize
        })
    }
}

/// 環境變數指定的預算；無效值忽略，並在 stderr 警告一次。
pub fn listing_budget_from_env() -> Option<usize> {
    let raw = crate::settings::env_or_claude(BUDGET_ENV)?;
    let budget = parse_budget(&raw);
    if budget.is_none() {
        static WARNED: Once = Once::new();
        WARNED.call_once(|| eprintln!("warning: 忽略 {BUDGET_ENV}：必須是正整數"));
    }
    budget
}

fn parse_budget(raw: &str) -> Option<usize> {
    raw.trim().parse().ok().filter(|&n| n > 0)
}

#[cfg(test)]
mod tests;
