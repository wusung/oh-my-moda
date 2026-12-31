//! Model 定價與花費計算（供 `ommd usage` / `ommd cost` / `ommd stats` 與
//! statusLine payload 共用）。組織自訂費率見 [`crate::model_pricing`]。
//!
//! 所有花費數字為本機估算（list price × data residency 1.1×，非帳單依據）。

use crate::model_pricing::{ModelPricing, PriceRule};

/// Data residency 費率（REQ-081 Session 區塊：1.1×）。
pub const DATA_RESIDENCY_FACTOR: f64 = 1.1;

/// 單次請求的提示（含快取讀寫）超過此 token 數時，適用 [`ModelPrice::long_prompt`]。
pub const LONG_PROMPT_TOKENS: u64 = 100_000;

/// 每 1M tokens 的 list price（USD）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ModelPrice {
    pub input_per_million: f64,
    pub output_per_million: f64,
    pub cache_read_per_million: f64,
    /// 保留 5 分鐘的快取寫入。
    pub cache_write_per_million: f64,
    /// 保留 1 小時的快取寫入。
    pub cache_write_1h_per_million: f64,
    /// 長提示請求的單價；`None` 代表不分級。
    pub long_prompt: Option<Box<ModelPrice>>,
}

/// 單一模型的用量統計。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ModelUsage {
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub cache_read_tokens: u64,
    /// 全部快取寫入。
    pub cache_write_tokens: u64,
    /// `cache_write_tokens` 中保留 1 小時的部分。
    pub cache_write_1h_tokens: u64,
    /// 以上各項中屬於長提示請求的部分。
    pub long_prompt: Option<Box<ModelUsage>>,
}

impl ModelUsage {
    /// 加入一次請求的用量。是否為長提示逐次判斷，不看累計。
    pub fn add_request(&mut self, request: &ModelUsage) {
        self.add(request);
        if request.input_tokens + request.cache_read_tokens + request.cache_write_tokens > LONG_PROMPT_TOKENS {
            self.long_prompt.get_or_insert_with(Default::default).add(request);
        }
    }

    pub fn is_empty(&self) -> bool {
        self.total_tokens() == 0
    }

    /// 輸入、輸出與快取讀寫的總和。
    pub fn total_tokens(&self) -> u64 {
        self.input_tokens + self.output_tokens + self.cache_read_tokens + self.cache_write_tokens
    }

    fn add(&mut self, other: &ModelUsage) {
        self.input_tokens += other.input_tokens;
        self.output_tokens += other.output_tokens;
        self.cache_read_tokens += other.cache_read_tokens;
        self.cache_write_tokens += other.cache_write_tokens;
        self.cache_write_1h_tokens += other.cache_write_1h_tokens;
    }
}

/// input、output、快取讀取、快取寫入 5 分鐘、快取寫入 1 小時。
type Row = [f64; 5];

/// 模型定價表（list price，僅供本機估算；非官方帳單）。名稱為 [`table_key`] 的結果。
/// 來源：platform.claude.com `about-claude/pricing`（2026-12-30）；Haiku 3.5、Haiku 3 已不在該頁，為停用前的單價。
const TABLE: &[(&[&str], Row)] = &[
    (&["claude-3-5-haiku", "claude-haiku-3-5"], [0.80, 4.0, 0.08, 1.0, 1.60]),
    (&["claude-3-haiku", "claude-haiku-3"], [0.25, 1.25, 0.03, 0.30, 0.50]),
    (&["claude-fable-5", "claude-mythos-5"], [10.0, 50.0, 1.0, 12.50, 20.0]),
    (&["claude-fable-5-1", "claude-mythos-5-1"], [10.0, 50.0, 0.25, 12.50, 20.0]),
    (&["claude-fable-5-2", "claude-mythos-5-2"], [8.0, 40.0, 0.20, 10.0, 16.0]),
    (&["claude-haiku-4-5"], [1.0, 5.0, 0.10, 1.25, 2.0]),
    (&["claude-haiku-5-5"], [0.10, 0.50, 0.01, 0.125, 0.20]),
    (&["claude-opus-4", "claude-opus-4-0", "claude-opus-4-1"], [15.0, 75.0, 1.50, 18.75, 30.0]),
    (&["claude-opus-4-5", "claude-opus-4-6", "claude-opus-4-7", "claude-opus-4-8", "claude-opus-5"], [5.0, 25.0, 0.50, 6.25, 10.0]),
    (&["claude-opus-5-5", "claude-opus-5-6"], [4.0, 20.0, 0.20, 5.0, 8.0]),
    (&["claude-sonnet-4", "claude-sonnet-4-0", "claude-sonnet-4-5", "claude-sonnet-4-6"], [3.0, 15.0, 0.30, 3.75, 6.0]),
    (&["claude-sonnet-5"], [2.0, 10.0, 0.20, 2.50, 4.0]),
    (&["claude-sonnet-5-5", "claude-sonnet-5-6"], [2.0, 10.0, 0.10, 2.50, 4.0]),
];

/// 提示超過 [`LONG_PROMPT_TOKENS`] 的請求適用的單價。
const LONG_PROMPT_TABLE: &[(&str, Row)] = &[("claude-haiku-5-5", [0.50, 2.50, 0.05, 0.625, 1.0])];

fn price([input, output, cache_read, cache_write, cache_write_1h]: Row) -> ModelPrice {
    ModelPrice {
        input_per_million: input,
        output_per_million: output,
        cache_read_per_million: cache_read,
        cache_write_per_million: cache_write,
        cache_write_1h_per_million: cache_write_1h,
        long_prompt: None,
    }
}

/// 正規化模型名稱：小寫、去掉 provider 前綴（`anthropic/`）。
pub fn normalize_model(model: &str) -> String {
    let lower = model.trim().to_ascii_lowercase();
    lower.rsplit('/').next().unwrap_or(&lower).to_string()
}

/// 價格表用的名稱：去掉供應商前綴與 `@…`、`:…`、`[1m]`、`-v1`、`-latest`、日期等後綴，版號一律用 `-`。
fn table_key(model: &str) -> String {
    let norm = normalize_model(model);
    let name = norm.rsplit("anthropic.").next().unwrap_or(&norm); // Bedrock：`us.anthropic.claude-…`
    let name = name.split(['@', ':', '[']).next().unwrap_or(name);
    let mut key = name.replace('.', "-");
    let is_suffix = |s: &str| s == "latest" || s == "v1" || s == "v2" || (s.len() == 8 && s.bytes().all(|b| b.is_ascii_digit()));
    while let Some((rest, _)) = key.rsplit_once('-').filter(|(_, last)| is_suffix(last)) {
        key = rest.to_string();
    }
    key
}

/// 查詢模型 list price。表中沒有的名稱回傳 `None`，不依 opus、sonnet、haiku 等系列推測（D-238）。
pub fn model_price(model: &str) -> Option<ModelPrice> {
    let key = table_key(model);
    let (_, row) = TABLE.iter().find(|(names, _)| names.contains(&key.as_str()))?;
    let long = LONG_PROMPT_TABLE.iter().find(|(name, _)| *name == key);
    Some(ModelPrice { long_prompt: long.map(|(_, row)| Box::new(price(*row))), ..price(*row) })
}

/// 計算單一模型的預估花費（USD）。
pub fn estimated_cost_usd(usage: &ModelUsage, price: ModelPrice, pricing_factor: f64) -> f64 {
    list_cost_usd(usage, &price) * pricing_factor * DATA_RESIDENCY_FACTOR
}

/// 依單價計算，不乘任何係數；長提示的部分用長提示單價。
pub fn list_cost_usd(usage: &ModelUsage, price: &ModelPrice) -> f64 {
    let mut cost = tokens_cost(usage, price);
    if let (Some(long), Some(long_price)) = (&usage.long_prompt, &price.long_prompt) {
        cost += tokens_cost(long, long_price) - tokens_cost(long, price);
    }
    cost
}

/// 全部以同一組單價計算。
fn tokens_cost(usage: &ModelUsage, price: &ModelPrice) -> f64 {
    let write_5m = usage.cache_write_tokens.saturating_sub(usage.cache_write_1h_tokens);
    let parts = [
        (usage.input_tokens, price.input_per_million),
        (usage.output_tokens, price.output_per_million),
        (usage.cache_read_tokens, price.cache_read_per_million),
        (write_5m, price.cache_write_per_million),
        (usage.cache_write_1h_tokens, price.cache_write_1h_per_million),
    ];
    parts.iter().map(|(tokens, rate)| *tokens as f64 / 1_000_000.0 * rate).sum()
}

/// 依 managed settings `modelPricing` 解析單一模型的花費：
/// 回傳 `(花費, 是否採用組織費率)`；無 list price 也無組織費率時回傳 `None`。
pub fn model_cost(model: &str, usage: &ModelUsage, pricing: &ModelPricing) -> Option<(f64, bool)> {
    effective_price(model, pricing).map(|(price, factor, managed)| (estimated_cost_usd(usage, price, factor), managed))
}

/// 模型適用的單價、倍率，以及是否採用組織費率；無 list price 也無組織費率時回傳 `None`。
pub fn effective_price(model: &str, pricing: &ModelPricing) -> Option<(ModelPrice, f64, bool)> {
    // 自訂供應商的模型：只採用以完整名稱設定的絕對費率（Rates）。
    // 不查內建價格表，不套用 `*`，也不套用倍率（沒有可相乘的單價）。
    if let Some((provider, _)) = model.split_once('/') {
        if pricing.custom_providers.contains(provider) {
            return match pricing.rule_for(model) {
                Some(PriceRule::Rates(r)) => Some((
                    ModelPrice {
                        input_per_million: r.input,
                        output_per_million: r.output,
                        cache_read_per_million: r.cache_read,
                        cache_write_per_million: r.cache_write_5m,
                        cache_write_1h_per_million: r.cache_write_1h,
                        long_prompt: None,
                    },
                    1.0,
                    true,
                )),
                // Multiplier（`*` / 倍率）或無規則 → None
                _ => None,
            };
        }
    }

    let list = model_price(model);
    let cc_multiplier = pricing.multiplier;
    let factor_mult = cc_multiplier.unwrap_or(1.0);
    match pricing.rule_for(model) {
        Some(PriceRule::Multiplier(f)) => list.map(|p| (p, f * factor_mult, true)),
        Some(PriceRule::Rates(r)) => {
            let p = ModelPrice {
                input_per_million: r.input,
                output_per_million: r.output,
                cache_read_per_million: r.cache_read,
                cache_write_per_million: r.cache_write_5m,
                cache_write_1h_per_million: r.cache_write_1h,
                long_prompt: None,
            };
            Some((p, factor_mult, true))
        }
        None => list.map(|p| (p, factor_mult, cc_multiplier.is_some())),
    }
}

#[cfg(test)]
mod tests;
