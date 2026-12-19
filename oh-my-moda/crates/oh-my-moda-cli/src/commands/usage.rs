//! `ommd usage` / `ommd cost` / `ommd stats` — Session 用量與預估花費（REQ-081）。
//!
//! 僅讀本機統計（session history、settings），不發計費 API 請求（NFR-081-01）。
//! 所有花費數字為本機估算（list price × data residency 1.1×，非帳單依據）。
//! `/cost` 與 `/stats` 為 `/usage` 別名。

use crate::*;
use clap::Args;
use oh_my_moda_agent::cli_session_store::SessionStore;
use oh_my_moda_agent::history::{estimate_tokens, read_history, HistoryEntry};
use std::collections::HashMap;
use std::fmt::Write;

/// Data residency 費率（REQ-081 Session 區塊：1.1×）。
const DATA_RESIDENCY_FACTOR: f64 = 1.1;

/// 每 1M tokens 的 list price（USD）。
#[derive(Debug, Clone, Default)]
struct ModelPrice {
    input_per_million: f64,
    output_per_million: f64,
    cache_read_per_million: f64,
    cache_write_per_million: f64,
}

/// 單一模型的用量統計。
#[derive(Debug, Clone, Default)]
struct ModelUsage {
    input_tokens: u64,
    output_tokens: u64,
    cache_read_tokens: u64,
    cache_write_tokens: u64,
}

/// Session 級用量統計。
#[derive(Debug, Clone, Default)]
struct SessionStats {
    models: HashMap<String, ModelUsage>,
    total_input_tokens: u64,
    total_output_tokens: u64,
    total_cache_read_tokens: u64,
    total_cache_write_tokens: u64,
}

/// plan usage breakdown 的單一資源項（share ≥10% 才列出）。
#[derive(Debug, Clone, Default)]
struct ResourceUsage {
    name: String,
    tokens: u64,
    share: f64,
}

/// 模型定價表（list price，僅供本機估算；非官方帳單）。
fn model_price_table() -> HashMap<String, ModelPrice> {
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

/// 查詢模型定價（未知模型回傳 None）。
fn model_price(model: &str) -> Option<ModelPrice> {
    model_price_table().get(model).cloned()
}

/// 計算單一模型的預估花費（USD）。
fn estimated_cost_usd(usage: &ModelUsage, price: ModelPrice, pricing_factor: f64) -> f64 {
    let mut cost = 0.0;
    cost += usage.input_tokens as f64 / 1_000_000.0 * price.input_per_million;
    cost += usage.output_tokens as f64 / 1_000_000.0 * price.output_per_million;
    cost += usage.cache_read_tokens as f64 / 1_000_000.0 * price.cache_read_per_million;
    cost += usage.cache_write_tokens as f64 / 1_000_000.0 * price.cache_write_per_million;
    cost * pricing_factor * DATA_RESIDENCY_FACTOR
}

/// 從 history entries 統計用量（純函式，未分模型時歸入 "default"）。
fn stats_from_history(entries: &[HistoryEntry]) -> SessionStats {
    let mut stats = SessionStats::default();
    for entry in entries {
        match entry {
            HistoryEntry::User { text } => {
                stats.total_input_tokens += estimate_tokens(text);
            }
            HistoryEntry::Assistant { text, .. } => {
                stats.total_output_tokens += estimate_tokens(text);
            }
            HistoryEntry::ToolResult { content, .. } => {
                stats.total_output_tokens += estimate_tokens(content);
            }
        }
    }
    if stats.total_input_tokens > 0 || stats.total_output_tokens > 0 {
        stats.models.insert(
            "default".to_string(),
            ModelUsage {
                input_tokens: stats.total_input_tokens,
                output_tokens: stats.total_output_tokens,
                ..Default::default()
            },
        );
    }
    stats
}

/// 讀取指定 session 的歷史並統計。
fn session_stats(session_id: &uuid::Uuid) -> Option<SessionStats> {
    let store = SessionStore::with_default_dir();
    let path = store.messages_path(session_id);
    let entries = read_history(&path).ok()?;
    Some(stats_from_history(&entries))
}

/// 計算 plan usage breakdown（按資源歸因，share ≥10% 才列出，依 tokens 降冪）。
fn plan_breakdown(resources: &[(&str, u64)]) -> Vec<ResourceUsage> {
    let total: u64 = resources.iter().map(|(_, t)| *t).sum();
    if total == 0 {
        return Vec::new();
    }
    let mut out: Vec<ResourceUsage> = resources
        .iter()
        .map(|(name, tokens)| ResourceUsage {
            name: name.to_string(),
            tokens: *tokens,
            share: *tokens as f64 / total as f64 * 100.0,
        })
        .filter(|r| r.share >= 10.0)
        .collect();
    out.sort_by(|a, b| b.tokens.cmp(&a.tokens));
    out
}

/// 從 managed settings 取得定價因子（預設 1.0＝list price）。
fn managed_pricing_factor(_settings: &oh_my_moda_config::settings::Settings) -> f64 {
    // REQ-081 FR-081-02：managed settings 有 modelPricing 時使用其費率。
    // 目前組織管理平面未實作，預設 list price（因子 1.0）。
    1.0
}

/// `ommd usage` / `ommd cost` / `ommd stats` 參數。
#[derive(Debug, Args)]
pub(crate) struct UsageArgs {
    /// 顯示詳細分解（技能／subagent／plugin／MCP server 歸因）。
    #[clap(long, action = clap::ArgAction::SetTrue)]
    pub(crate) detail: bool,
}

/// 執行 `ommd usage` / `ommd cost` / `ommd stats`（讀取 OMMD_SESSION_ID 環境變數）。
pub(crate) fn run(args: UsageArgs) {
    let settings = oh_my_moda_config::settings::Settings::load_with_report(false).settings;
    let pricing_factor = managed_pricing_factor(&settings);

    let session_id = std::env::var("OMMD_SESSION_ID")
        .ok()
        .and_then(|s| uuid::Uuid::parse_str(&s).ok());
    let stats = session_id.as_ref().and_then(|id| session_stats(id));

    print!("{}", build_usage_output(stats.as_ref(), pricing_factor, args.detail));
}

/// 執行 `ommd usage` 並以指定 session ID 回傳輸出字串（供斜線命令使用）。
pub(crate) fn run_with_session(session_id: Option<&uuid::Uuid>, args: UsageArgs) -> String {
    let settings = oh_my_moda_config::settings::Settings::load_with_report(false).settings;
    let pricing_factor = managed_pricing_factor(&settings);
    let stats = session_id.and_then(|id| session_stats(id));
    build_usage_output(stats.as_ref(), pricing_factor, args.detail)
}

/// 建構 Session 區塊與 Prompt cache 行（有 stats 時）。
fn build_usage_section(stats: &SessionStats, pricing_factor: f64, detail: bool) -> String {
    let mut out = String::new();
    let rate_label = if pricing_factor < 1.0 {
        " (at your organization's configured rates)"
    } else {
        ""
    };

    let mut total_cost = 0.0;
    for (model, usage) in &stats.models {
        if let Some(price) = model_price(model) {
            total_cost += estimated_cost_usd(usage, price, pricing_factor);
        }
    }

    writeln!(out, "ommd usage").unwrap();
    writeln!(out, "============").unwrap();
    writeln!(out).unwrap();
    writeln!(out, "Session 區塊：").unwrap();
    writeln!(out, "  預估花費：${:.2}{}（估算，非帳單依據）", total_cost, rate_label).unwrap();
    writeln!(out, "  總輸入 tokens：{}", stats.total_input_tokens).unwrap();
    writeln!(out, "  總輸出 tokens：{}", stats.total_output_tokens).unwrap();
    if stats.total_cache_read_tokens > 0 {
        writeln!(out, "  總 cache 讀 tokens：{}", stats.total_cache_read_tokens).unwrap();
    }
    if stats.total_cache_write_tokens > 0 {
        writeln!(out, "  總 cache 寫 tokens：{}", stats.total_cache_write_tokens).unwrap();
    }
    // History 檔案僅記錄訊息內容，不記錄 API 耗時、牆鐘時間與行數增刪；
    // 這三項由後端計費平面提供時再補實作（REQ-081 開放問題）。
    writeln!(out, "  API 時間：本機未記錄").unwrap();
    writeln!(out, "  牆鐘時間：本機未記錄").unwrap();
    writeln!(out, "  行數增刪：本機未記錄").unwrap();
    writeln!(out).unwrap();
    writeln!(out, "分模型用量：").unwrap();
    for (model, usage) in &stats.models {
        let price = match model_price(model) {
            Some(p) => p,
            None => continue,
        };
        let cost = estimated_cost_usd(usage, price, pricing_factor);
        writeln!(out, "  {}:", model).unwrap();
        writeln!(out, "    input: {} tokens", usage.input_tokens).unwrap();
        writeln!(out, "    output: {} tokens", usage.output_tokens).unwrap();
        if usage.cache_read_tokens > 0 {
            writeln!(out, "    cache read: {} tokens", usage.cache_read_tokens).unwrap();
        }
        if usage.cache_write_tokens > 0 {
            writeln!(out, "    cache write: {} tokens", usage.cache_write_tokens).unwrap();
        }
        writeln!(out, "    預估花費：${:.2}（估算，非帳單依據）", cost).unwrap();
    }
    writeln!(out).unwrap();
    writeln!(out, "Prompt cache：no prompt caching reported by the API").unwrap();

    if detail {
        writeln!(out).unwrap();
        writeln!(out, "Plan usage breakdown（本機近似，不含其他裝置/claude.ai）：").unwrap();
        let breakdown = plan_breakdown(&[]);
        if breakdown.is_empty() {
            writeln!(out, "  （無可用歸因資料）").unwrap();
        } else {
            for r in &breakdown {
                writeln!(out, "  {}: {} tokens ({:.0}% share)", r.name, r.tokens, r.share).unwrap();
            }
        }
    }
    out
}

/// 建構完整的 usage 輸出字串（含無 session 時的降級訊息）。
fn build_usage_output(stats: Option<&SessionStats>, pricing_factor: f64, detail: bool) -> String {
    let mut out = String::new();
    match stats {
        Some(s) => out.push_str(&build_usage_section(s, pricing_factor, detail)),
        None => {
            writeln!(out, "ommd usage").unwrap();
            writeln!(out, "============").unwrap();
            writeln!(out).unwrap();
            writeln!(out, "Session 區塊：資料不足（無可用 session 歷史。）").unwrap();
            writeln!(out, "預估花費：$0.00（估算，非帳單依據）").unwrap();
            writeln!(out).unwrap();
            writeln!(out, "Prompt cache：no prompt caching reported by the API").unwrap();
        }
    }
    out
}

/// `ommd usage-credits` — 管理超額用量額度（REQ-081 FR-081-06）。
///
/// 非互動模式（`-p` / `--print`）下不發任何網路請求，僅印出提示並結束。
pub(crate) fn run_usage_credits(is_print_mode: bool) {
    print!("{}", usage_credits_output(is_print_mode));
}

/// 建構 `usage-credits` 輸出文字（純函式，方便單元測試；不發任何網路請求）。
pub(crate) fn usage_credits_output(is_print_mode: bool) -> String {
    if is_print_mode {
        // FR-081-06：非互動模式下不送出請求，印出提示即止。
        return "Usage credits：非互動模式（-p）下不發送任何網路請求，僅列印提示。\n請在互動模式下執行 /usage-credits 以查看或申請超額用量額度。\n".to_string();
    }
    "Usage credits：管理超額用量額度。\n本指令於非互動模式下不發送任何網路請求。\n請在互動模式下使用 /usage-credits 查看或申請額度。\n".to_string()
}

#[cfg(test)]
mod tests;
