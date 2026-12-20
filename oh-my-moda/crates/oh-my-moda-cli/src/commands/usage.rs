//! `ommd usage` / `ommd cost` / `ommd stats` — Session 用量與預估花費（REQ-081）。
//!
//! 僅讀本機統計（session history、settings），不發計費 API 請求（NFR-081-01）。
//! 所有花費數字為本機估算（list price × data residency 1.1×，非帳單依據）。
//! `/cost` 與 `/stats` 為 `/usage` 別名。

mod breakdown;
mod plan;

pub(crate) use breakdown::Window;
#[cfg(test)]
use breakdown::plan_breakdown;
use clap::Args;
use oh_my_moda_agent::cli_session_store::SessionStore;
use oh_my_moda_agent::history::{estimate_tokens, read_history, HistoryEntry};
use oh_my_moda_config::model_pricing::{ModelPricing, PriceRule};
use oh_my_moda_model::traits::Usage;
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
pub(crate) struct SessionStats {
    models: HashMap<String, ModelUsage>,
    pub(crate) total_input_tokens: u64,
    pub(crate) total_output_tokens: u64,
    pub(crate) total_cache_read_tokens: u64,
    pub(crate) total_cache_write_tokens: u64,
    /// 真的是否全部以 estimate_tokens 推算（任一助手行缺 API usage 時為 true）。
    pub(crate) estimated: bool,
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

/// 正規化模型名稱：小寫、去掉 provider 前綴（`anthropic/`）。
fn normalize_model(model: &str) -> String {
    let lower = model.trim().to_ascii_lowercase();
    lower.rsplit('/').next().unwrap_or(&lower).to_string()
}

/// 查詢模型 list price：先比對完整名稱（`.`／`-` 版號皆可），再依 opus／sonnet／haiku
/// 家族取最新一代；未知模型回傳 None。
fn model_price(model: &str) -> Option<ModelPrice> {
    let table = model_price_table();
    let norm = normalize_model(model);
    if let Some(p) = table.get(&norm) {
        return Some(p.clone());
    }
    let dotted = norm.replacen("-4-5", "-4.5", 1).replacen("-3-5", "-3.5", 1);
    if let Some(p) = table.get(&dotted) {
        return Some(p.clone());
    }
    let family = [("opus", "claude-opus-4.5"), ("sonnet", "claude-sonnet-4.5"), ("haiku", "claude-haiku-3.5")]
        .iter()
        .find(|(f, _)| norm.contains(f))?;
    table.get(family.1).cloned()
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

/// 依 managed settings `modelPricing` 解析單一模型的花費：
/// 回傳 `(花費, 是否採用組織費率)`；無 list price 也無組織費率時回傳 `None`。
fn model_cost(model: &str, usage: &ModelUsage, pricing: &ModelPricing) -> Option<(f64, bool)> {
    let list = model_price(model);
    match pricing.rule_for(model) {
        Some(PriceRule::Multiplier(f)) => list.map(|p| (estimated_cost_usd(usage, p, f), true)),
        Some(PriceRule::Rates(r)) => {
            let p = ModelPrice {
                input_per_million: r.input,
                output_per_million: r.output,
                cache_read_per_million: r.cache_read,
                cache_write_per_million: r.cache_write,
            };
            Some((estimated_cost_usd(usage, p, 1.0), true))
        }
        None => list.map(|p| (estimated_cost_usd(usage, p, 1.0), false)),
    }
}

/// 從 history entries 統計用量（純函式；全部歸入目前模型 `model`）。
/// tool result 會回送給模型，計為 input tokens。
///
/// 優先以 transcript assistant 行的 API `usage` 加總；若任一助手行缺少
/// `usage`（舊紀錄），整組退回以文字長度估算，並標記 `estimated`。
pub(crate) fn stats_from_history(entries: &[HistoryEntry], model: &str) -> SessionStats {
    let mut stats = SessionStats::default();
    let assistant_entries: Vec<&HistoryEntry> = entries
        .iter()
        .filter(|e| matches!(e, HistoryEntry::Assistant { .. }))
        .collect();
    let all_have_usage = !assistant_entries.is_empty()
        && assistant_entries
            .iter()
            .all(|e| matches!(e, HistoryEntry::Assistant { usage: Some(_), .. }));

    if all_have_usage {
        for entry in entries {
            if let HistoryEntry::Assistant { usage, .. } = entry {
                let u = usage.as_ref().unwrap();
                stats.total_input_tokens += u.input_tokens;
                stats.total_output_tokens += u.output_tokens;
            }
        }
    } else {
        stats.estimated = true;
        for entry in entries {
            match entry {
                HistoryEntry::User { text } => {
                    stats.total_input_tokens += estimate_tokens(text);
                }
                HistoryEntry::Assistant { text, tool_calls, usage: _ } => {
                    stats.total_output_tokens += estimate_tokens(text);
                    for call in tool_calls {
                        stats.total_output_tokens += estimate_tokens(&call.arguments.to_string());
                    }
                }
                HistoryEntry::ToolResult { content, .. } => {
                    stats.total_input_tokens += estimate_tokens(content);
                }
            }
        }
    }

    if stats.total_input_tokens > 0 || stats.total_output_tokens > 0 {
        stats.models.insert(
            model.to_string(),
            ModelUsage {
                input_tokens: stats.total_input_tokens,
                output_tokens: stats.total_output_tokens,
                ..Default::default()
            },
        );
    }
    stats
}

/// 讀取指定 session 的歷史並統計（歷史檔不存在 → None）。
fn session_stats(store: &SessionStore, session_id: &uuid::Uuid, model: &str) -> Option<SessionStats> {
    let entries = read_history(&store.messages_path(session_id)).ok()?;
    Some(stats_from_history(&entries, model))
}

/// `ommd usage` / `ommd cost` / `ommd stats` 參數。
#[derive(Debug, Args)]
pub(crate) struct UsageArgs {
    /// 顯示詳細分解（技能／subagent／plugin／MCP server 歸因）。
    #[clap(long, action = clap::ArgAction::SetTrue)]
    pub(crate) detail: bool,
    /// 歸因視窗：`d`（24h，預設）或 `w`（7d）；指定時隱含 --detail。
    #[clap(long, value_parser = breakdown::parse_window)]
    pub(crate) window: Option<Window>,
}

fn now_unix() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// 執行 `ommd usage` / `ommd cost` / `ommd stats`。
/// session 取自 `OMMD_SESSION_ID`，其次為全域 `--session-id`。
pub(crate) async fn run(args: UsageArgs, session_flag: Option<String>) {
    let settings = oh_my_moda_config::settings::Settings::load_with_report(false).settings;
    let model = settings.model_name();
    let (pricing, warnings) = oh_my_moda_config::model_pricing::load_managed();
    for w in &warnings {
        eprintln!("ommd usage：{w}");
    }
    let store = SessionStore::with_default_dir();
    let session_id = std::env::var("OMMD_SESSION_ID")
        .ok()
        .or(session_flag)
        .and_then(|s| uuid::Uuid::parse_str(s.trim()).ok());
    let stats = session_id.as_ref().and_then(|id| session_stats(&store, id, &model));

    let mut out = build_usage_output(stats.as_ref(), &pricing);
    out.push('\n');
    out.push_str(&plan::section(now_unix()).await);
    if args.detail || args.window.is_some() {
        let window = args.window.unwrap_or_default();
        let att = breakdown::collect_window(&SessionStore::default_dir(), window, std::time::SystemTime::now());
        out.push('\n');
        out.push_str(&breakdown::render(&att, window));
    }
    print!("{out}");
}

/// 建構 Session 區塊與 Prompt cache 行（有 stats 時）。
fn build_usage_section(stats: &SessionStats, pricing: &ModelPricing) -> String {
    let mut out = String::new();
    let mut total_cost = 0.0;
    let mut configured = false;
    let mut models: Vec<_> = stats.models.iter().collect();
    models.sort_by(|a, b| a.0.cmp(b.0));
    let costs: Vec<_> = models.iter().map(|(m, u)| model_cost(m, u, pricing)).collect();
    for (cost, org) in costs.iter().flatten() {
        total_cost += cost;
        configured |= *org;
    }
    let rate_label = if configured { " (at your organization's configured rates)" } else { "" };

    writeln!(out, "ommd usage").unwrap();
    writeln!(out, "============").unwrap();
    writeln!(out).unwrap();
    writeln!(out, "Session 區塊：").unwrap();
    writeln!(out, "  Estimated cost（預估花費）：${:.4}{}（估算，非帳單依據）", total_cost, rate_label).unwrap();
    writeln!(
        out,
        "  總輸入 tokens：{}{}",
        stats.total_input_tokens,
        if stats.estimated { "（估算）" } else { "" }
    )
    .unwrap();
    writeln!(
        out,
        "  總輸出 tokens：{}{}",
        stats.total_output_tokens,
        if stats.estimated { "（估算）" } else { "" }
    )
    .unwrap();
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
    for ((model, usage), cost) in models.iter().zip(&costs) {
        writeln!(out, "  {}:", model).unwrap();
        writeln!(out, "    input: {} tokens", usage.input_tokens).unwrap();
        writeln!(out, "    output: {} tokens", usage.output_tokens).unwrap();
        if usage.cache_read_tokens > 0 {
            writeln!(out, "    cache read: {} tokens", usage.cache_read_tokens).unwrap();
        }
        if usage.cache_write_tokens > 0 {
            writeln!(out, "    cache write: {} tokens", usage.cache_write_tokens).unwrap();
        }
        match cost {
            Some((c, _)) => writeln!(out, "    預估花費：${:.4}（估算，非帳單依據）", c).unwrap(),
            None => writeln!(
                out,
                "    預估花費：無 list price，未計入（可由 managed settings modelPricing 設定費率）"
            )
            .unwrap(),
        }
    }
    writeln!(out).unwrap();
    writeln!(out, "Prompt cache：no prompt caching reported by the API").unwrap();
    out
}

/// 建構 Session 輸出字串（含無 session 時的降級訊息）。
fn build_usage_output(stats: Option<&SessionStats>, pricing: &ModelPricing) -> String {
    let mut out = String::new();
    match stats {
        Some(s) => out.push_str(&build_usage_section(s, pricing)),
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

/// 以 transcript 的 API usage 加上 `modelPricing` 計算單一模型的總花費（USD）。
/// 供 statusLine payload 與 stream-json 結果呼叫；無 list price 亦無組織費率時回傳 None。
pub(crate) fn cost_for_usage(
    model: &str,
    input_tokens: u64,
    output_tokens: u64,
    pricing: &ModelPricing,
) -> Option<f64> {
    let usage = ModelUsage {
        input_tokens,
        output_tokens,
        ..Default::default()
    };
    model_cost(model, &usage, pricing).map(|(c, _)| c)
}

#[cfg(test)]
mod tests;
