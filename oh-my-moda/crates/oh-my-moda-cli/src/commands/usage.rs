//! `ommd usage` / `ommd cost` / `ommd stats` — Session 用量與預估花費（REQ-081）。
//!
//! 僅讀本機統計（session history、settings），不發計費 API 請求（NFR-081-01）。
//! 所有花費數字為本機估算（list price × data residency 1.1×，非帳單依據）。
//! `/cost` 與 `/stats` 為 `/usage` 別名。

mod breakdown;
pub(crate) mod plan;

pub(crate) use breakdown::Window;
#[cfg(test)]
use breakdown::plan_breakdown;
use clap::Args;
use oh_my_moda_agent::cli_session_store::SessionStore;
use oh_my_moda_config::price_table::{DATA_RESIDENCY_FACTOR, ModelPrice, ModelUsage, estimated_cost_usd, model_cost, model_price, model_price_table, normalize_model};
use oh_my_moda_agent::history::{estimate_tokens, HistoryEntry};
use oh_my_moda_config::model_pricing::ModelPricing;
use std::collections::HashMap;
use std::fmt::Write;

/// Session 級用量統計。
#[derive(Debug, Clone, Default)]
struct SessionStats {
    models: HashMap<String, ModelUsage>,
    total_input_tokens: u64,
    total_output_tokens: u64,
    total_cache_read_tokens: u64,
    total_cache_write_tokens: u64,
    /// 任何紀錄缺少 API usage 而退回本地估算時為 true。
    estimated: bool,
}

/// 從 history entries 統計用量（純函式；全部歸入目前模型 `model`）。
///
/// FR-081-11：助手回覆有端點 `usage` 時，該次請求的輸入 token 只採端點數字，不再
/// 加上使用者輸入、注入內容或工具結果的估算；僅會話結尾未被任何助手回覆吸收的
/// 輸入（請求中斷）才退回估算並標示 `estimated`。
fn stats_from_history(entries: &[HistoryEntry], model: &str) -> SessionStats {
    let mut stats = SessionStats::default();
    /// 尚未被助手端點 usage 吸收的輸入估算（使用者／注入／工具結果）。
    let mut pending_input_estimate: u64 = 0;
    for entry in entries {
        match entry {
            HistoryEntry::User { text } | HistoryEntry::Injected { text } => {
                pending_input_estimate += estimate_tokens(text);
            }
            HistoryEntry::ToolResult { content, .. } => {
                pending_input_estimate += estimate_tokens(content);
            }
            HistoryEntry::Assistant { usage, text, tool_calls, .. } => {
                match usage {
                    Some(u) => {
                        stats.total_input_tokens += u.input_tokens;
                        stats.total_output_tokens += u.output_tokens;
                        stats.total_cache_read_tokens += u.cache_read_input_tokens;
                        stats.total_cache_write_tokens += u.cache_creation_input_tokens;
                        // 端點已回報該請求的全部輸入，pending 估算不重複計入。
                        pending_input_estimate = 0;
                    }
                    None => {
                        stats.estimated = true;
                        stats.total_input_tokens += pending_input_estimate;
                        stats.total_output_tokens += estimate_tokens(text);
                        for call in tool_calls {
                            stats.total_output_tokens += estimate_tokens(&call.arguments.to_string());
                        }
                        pending_input_estimate = 0;
                    }
                }
            }
        }
    }
    // 會話結尾沒有後續助手回覆的內容（請求中斷）：用估算並標示。
    if pending_input_estimate > 0 {
        stats.estimated = true;
        stats.total_input_tokens += pending_input_estimate;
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
    // REQ-310：摘要請求的用量計入會話成本（裁決 2）。
    let active = oh_my_moda_agent::history::read_active_history(&store.messages_path(session_id)).ok()?;
    let mut stats = stats_from_history(&active.entries, model);
    for u in &active.compaction.usages {
        stats.total_input_tokens += u.input_tokens;
        stats.total_output_tokens += u.output_tokens;
        stats.total_cache_read_tokens += u.cache_read_input_tokens;
        stats.total_cache_write_tokens += u.cache_creation_input_tokens;
        let m = stats.models.entry(model.to_string()).or_default();
        m.input_tokens += u.input_tokens;
        m.output_tokens += u.output_tokens;
        m.cache_read_tokens += u.cache_read_input_tokens;
        m.cache_write_tokens += u.cache_creation_input_tokens;
    }
    Some(stats)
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
    let session_id = std::env::var("OMMD_SESSION_ID")
        .ok()
        .or(session_flag)
        .and_then(|s| uuid::Uuid::parse_str(s.trim()).ok());
    let window = args.window.or(args.detail.then(Window::default));
    print!("{}", report(session_id, &settings.model_name(), window).await);
}

/// 組成完整輸出：Session、Plan usage，以及 `window` 有值時的 breakdown。
/// CLI 子命令、互動斜線指令與 `-p "/usage"` 都用這一份。
pub(crate) async fn report(session_id: Option<uuid::Uuid>, model: &str, window: Option<Window>) -> String {
    let (pricing, warnings) = oh_my_moda_config::model_pricing::load_managed();
    for w in &warnings {
        eprintln!("ommd usage：{w}");
    }
    let store = SessionStore::with_default_dir();
    let stats = session_id.as_ref().and_then(|id| session_stats(&store, id, model));

    let mut out = build_usage_output(stats.as_ref(), &pricing);
    out.push('\n');
    out.push_str(&plan::section(now_unix()).await);
    if let Some(window) = window {
        let att = breakdown::collect_window(&SessionStore::default_dir(), window, std::time::SystemTime::now());
        out.push('\n');
        out.push_str(&breakdown::render(&att, window));
    }
    out
}

/// 解析斜線指令 `/usage`、`/cost`、`/stats`（可接 `d`／`w`）；不是這類指令時回傳 `None`。
/// 沒有參數或參數無法辨識時用預設視窗（24h）。
pub(crate) fn parse_slash(input: &str) -> Option<Window> {
    let mut words = input.split_whitespace();
    if !matches!(words.next(), Some("/usage" | "/cost" | "/stats")) {
        return None;
    }
    Some(words.next().and_then(|w| breakdown::parse_window(w).ok()).unwrap_or_default())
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
    let est_label = if stats.estimated { "（部分為本地估算）" } else { "" };

    writeln!(out, "ommd usage").unwrap();
    writeln!(out, "============").unwrap();
    writeln!(out).unwrap();
    writeln!(out, "Session 區塊：").unwrap();
    writeln!(out, "  Estimated cost（預估花費）：${:.4}{}（估算，非帳單依據）", total_cost, rate_label).unwrap();
    writeln!(out, "  總輸入 tokens：{}{}", stats.total_input_tokens, est_label).unwrap();
    writeln!(out, "  總輸出 tokens：{}{}", stats.total_output_tokens, est_label).unwrap();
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

#[cfg(test)]
mod tests;
