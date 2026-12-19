//! `/context` slash command — context window usage visualization (REQ-080).
//!
//! Displays context window usage by category as a colored grid (default) or
//! list (narrow terminals). Local token counting only — no API requests.
use crate::cli_session_store::SessionStore;
use crate::history::{entry_tokens, estimate_tokens, read_history, HistoryEntry};
use std::cmp::min;
use std::fmt::Write;
use anyhow::Result;

/// Assumed context window in tokens when no model-specific value is known
/// (same default as history injection, REQ-010).
const CONTEXT_WINDOW: u64 = oh_my_moda_config::autocompact_window::ASSUMED_CONTEXT_WINDOW;
/// Capacity warning threshold (percent).
const WARN_THRESHOLD: u64 = 80;
/// Terminal width (columns) below which output degrades to a list.
const NARROW_WIDTH: u16 = 60;
/// Estimated tokens for the system prompt + built-in tool schemas.
const SYSTEM_PROMPT_TOKENS: u64 = 2048;
/// Estimated per-turn overhead.
const OTHER_TOKENS: u64 = 128;
/// Memory/AGENTS.md file probed from the current directory.
const MEMORY_FILE: &str = "AGENTS.md";
/// Bar width (columns) used inside the grid.
const BAR_WIDTH: usize = 24;
/// ANSI reset.
const C_RESET: &str = "\x1b[0m";
/// ANSI bold.
const C_BOLD: &str = "\x1b[1m";

/// One category of context usage.
#[derive(Debug, Clone)]
struct UsageCategory {
    key: &'static str,
    label: &'static str,
    tokens: u64,
    color: &'static str,
}

/// Full context usage report.
#[derive(Debug, Clone, Default)]
struct ContextReport {
    window: u64,
    used: u64,
    categories: Vec<UsageCategory>,
    top_items: Vec<TopItem>,
    all_items: Vec<AllItem>,
}

/// One top consuming item.
#[derive(Debug, Clone)]
struct TopItem {
    name: String,
    tokens: u64,
    category: &'static str,
    suggestion: &'static str,
}

/// One per-item breakdown entry (for `all` mode).
#[derive(Debug, Clone)]
struct AllItem {
    name: String,
    tokens: u64,
    category: &'static str,
}

/// Compute context usage report from the most recent session history.
fn compute_context_report(all: bool) -> ContextReport {
    let entries = load_recent_history();
    let history_tokens: u64 = entries.iter().map(|e| entry_tokens(e)).sum();

    let system_tokens = SYSTEM_PROMPT_TOKENS;
    let memory_tokens = memory_tokens();

    let used = history_tokens
        .saturating_add(system_tokens)
        .saturating_add(memory_tokens)
        .saturating_add(OTHER_TOKENS);

    let mut categories = vec![
        UsageCategory {
            key: "system",
            label: "系統提示詞／工具",
            tokens: system_tokens,
            color: "\x1b[34m", // blue
        },
        UsageCategory {
            key: "memory",
            label: "記憶／AGENTS.md",
            tokens: memory_tokens,
            color: "\x1b[35m", // magenta
        },
        UsageCategory {
            key: "history",
            label: "對話歷史",
            tokens: history_tokens,
            color: "\x1b[32m", // green
        },
        UsageCategory {
            key: "other",
            label: "其他",
            tokens: OTHER_TOKENS,
            color: "\x1b[33m", // yellow
        },
    ];
    categories.sort_by(|a, b| b.tokens.cmp(&a.tokens));

    let mut top_items: Vec<TopItem> = categories
        .iter()
        .filter(|c| c.tokens > 0)
        .map(|c| TopItem {
            name: c.label.to_string(),
            tokens: c.tokens,
            category: c.key,
            suggestion: suggestion_for(c.key),
        })
        .collect();
    top_items.sort_by(|a, b| b.tokens.cmp(&a.tokens));
    top_items.truncate(5);

    let mut all_items: Vec<AllItem> = categories
        .iter()
        .map(|c| AllItem {
            name: c.label.to_string(),
            tokens: c.tokens,
            category: c.key,
        })
        .collect();

    if all {
        for (i, e) in entries.iter().enumerate().take(60) {
            let t = entry_tokens(e);
            if t == 0 {
                continue;
            }
            let name = match e {
                HistoryEntry::User { text } => {
                    format!("使用者訊息 #{}({} 字元)", i + 1, text.chars().count())
                }
                HistoryEntry::Assistant { .. } => format!("助手回覆 #{}", i + 1),
                HistoryEntry::ToolResult { .. } => format!("工具結果 #{}", i + 1),
            };
            all_items.push(AllItem {
                name,
                tokens: t,
                category: "history",
            });
        }
    }

    ContextReport {
        window: CONTEXT_WINDOW,
        used,
        categories,
        top_items,
        all_items,
    }
}

/// 讀取最近一個非預設佔位會話的歷史項目。
fn load_recent_history() -> Vec<HistoryEntry> {
    let store = SessionStore::with_default_dir();
    let sessions = store.list_sessions();
    let Some(rec) = sessions
        .into_iter()
        .find(|s| s.id != "00000000-0000-0000-0000-000000000001")
    else {
        return Vec::new();
    };
    let Ok(id) = uuid::Uuid::parse_str(&rec.id) else {
        return Vec::new();
    };
    let path = store.messages_path(&id);
    read_history(&path).unwrap_or_default()
}

/// 嘗試從目前目錄讀取 AGENTS.md，回傳其估算 token 數；讀不到則回 0。
fn memory_tokens() -> u64 {
    match std::fs::read_to_string(MEMORY_FILE) {
        Ok(content) => estimate_tokens(&content),
        Err(_) => 0,
    }
}

/// 終端寬度（欄）；非 TTY 或讀取失敗時回傳預設 80。
fn term_width() -> u16 {
    console::Term::stdout()
        .size()
        .1
        .max(20)
}

/// 渲染完整輸出；寬度不足時降級為列表（NFR-080-03）。
fn render_context(report: &ContextReport, all: bool, width: u16) -> String {
    if width < NARROW_WIDTH {
        return render_list(report, all);
    }
    render_grid(report, all)
}

/// 彩色網格渲染。
fn render_grid(report: &ContextReport, all: bool) -> String {
    let mut out = String::new();
    let pct = usage_pct(report.used, report.window);
    let remaining = report.window.saturating_sub(report.used);
    let warn = pct >= WARN_THRESHOLD;
    let over = pct >= 100;

    let _ = writeln!(out, "╔════════════════════════════════════════════════════════════╗");
    let _ = writeln!(
        out,
        "║{:^62}║",
        format!("{} /context — 視窗使用量 ({} tokens){}", C_BOLD, report.window, C_RESET)
    );
    let _ = writeln!(out, "╠════════════════════════════════════════════════════════════╣");

    for c in &report.categories {
        let c_pct = if report.window > 0 {
            c.tokens * 100 / report.window
        } else {
            0
        };
        let bar = usage_bar(c_pct);
        let _ = writeln!(
            out,
            "║ {}{:<20}{} │{} {:>7} ({:>2}%)║",
            c.color,
            c.label,
            C_RESET,
            bar,
            c.tokens,
            c_pct
        );
    }

    let _ = writeln!(out, "╠════════════════════════════════════════════════════════════╣");
    let status_color = if over { "\x1b[31m" } else if warn { "\x1b[33m" } else { "\x1b[32m" };
    let _ = writeln!(
        out,
        "║ 已用 {:>8} / {:<8} ({:>2}%)   剩餘 {:<8}║",
        report.used,
        report.window,
        pct,
        remaining
    );
    let status = if over {
        format!(
            "{}⚠ 已超過上線 {} tokens，建議執行 /compact 釋放空間{}",
            status_color,
            report.used.saturating_sub(report.window),
            C_RESET
        )
    } else if warn {
        format!(
            "{}⚠ 接近上限（≥ {}%），建議執行 /compact 或清理記憶{}",
            status_color, WARN_THRESHOLD, C_RESET
        )
    } else {
        "✓ 正常（低於 80% 警告閾值）".to_string()
    };
    let _ = writeln!(out, "║ 狀態：{:<48}║", status);
    let _ = writeln!(out, "╠════════════════════════════════════════════════════════════╣");

    let _ = writeln!(out, "║ 最佳化建議：                                                ║");
    for item in &report.top_items {
        let _ = writeln!(
            out,
            "║  • {}: {} tokens → {}║",
            item.name, item.tokens, item.suggestion
        );
    }
    if report.top_items.is_empty() {
        let _ = writeln!(out, "║  (尚無可釋放的項目)                                       ║");
    }

    if all && !report.all_items.is_empty() {
        let _ = writeln!(out, "╠════════════════════════════════════════════════════════════╣");
        let _ = writeln!(out, "║ /context all — 逐項明細：                                   ║");
        for item in &report.all_items {
            let _ = writeln!(
                out,
                "║  {:<38} {:>7}║",
                item.name, item.tokens
            );
        }
    }

    let _ = writeln!(out, "╚════════════════════════════════════════════════════════════╝");
    out
}

/// 列表模式渲染（終端寬度 < 60 欄）。
fn render_list(report: &ContextReport, all: bool) -> String {
    let mut out = String::new();
    let pct = usage_pct(report.used, report.window);
    let remaining = report.window.saturating_sub(report.used);
    let warn = pct >= WARN_THRESHOLD;
    let over = pct >= 100;

    let _ = writeln!(out, "{} /context — 視窗使用量 ({} tokens){}", C_BOLD, report.window, C_RESET);
    for c in &report.categories {
        let c_pct = if report.window > 0 {
            c.tokens * 100 / report.window
        } else {
            0
        };
        let _ = writeln!(
            out,
            "  {}- {}: {} tokens ({}%){}",
            c.color, c.label, c.tokens, c_pct, C_RESET
        );
    }
    let _ = writeln!(
        out,
        "  已用 {} / {} ({}%)   剩餘 {}",
        report.used, report.window, pct, remaining
    );
    if over {
        let _ = writeln!(
            out,
            "  ⚠ 已超過上線 {} tokens，建議執行 /compact 釋放空間",
            report.used.saturating_sub(report.window)
        );
    } else if warn {
        let _ = writeln!(
            out,
            "  ⚠ 接近上限（≥ {}%），建議執行 /compact 或清理記憶",
            WARN_THRESHOLD
        );
    } else {
        let _ = writeln!(out, "  ✓ 正常（低於 80% 警告閾值）");
    }
    let _ = writeln!(out, "  最佳化建議：");
    for item in &report.top_items {
        let _ = writeln!(
            out,
            "  • {}: {} tokens → {}",
            item.name, item.tokens, item.suggestion
        );
    }
    if all {
        let _ = writeln!(out, "  /context all — 逐項明細：");
        for item in &report.all_items {
            let _ = writeln!(out, "    {}: {} tokens", item.name, item.tokens);
        }
    }
    out
}

/// 使用率百分比（整數）。
fn usage_pct(used: u64, window: u64) -> u64 {
    if window == 0 {
        0
    } else {
        used * 100 / window
    }
}

/// 長度固定的使用率條（█=已用，░=剩餘）。
fn usage_bar(pct: u64) -> String {
    let filled = min(BAR_WIDTH, (pct as usize) * BAR_WIDTH / 100);
    let mut s = String::with_capacity(BAR_WIDTH);
    for _ in 0..filled {
        s.push('█');
    }
    for _ in filled..BAR_WIDTH {
        s.push('░');
    }
    s
}

/// 各類別的最佳化建議。
fn suggestion_for(key: &str) -> &'static str {
    match key {
        "system" => "縮短系統提示詞或停用未使用的工具（REQ-013 tool-allowlist）",
        "memory" => "執行 /compact 或清理記憶檔案（REQ-008 memory）",
        "history" => "執行 /compact 將對話壓縮為摘要（REQ-009 context-compaction）",
        "other" => "檢查是否有大型工具輸出佔用空間",
        _ => "檢視各類佔用並釋放空間",
    }
}

/// Handle the /context command (REQ-080): visualize context window usage
/// as a colored grid (default) or list (narrow terminals). `all` expands
/// to a per-item breakdown. Local token counting only — no API requests.
pub(crate) async fn handle_context_command() -> anyhow::Result<Option<String>> {
    let all = false; // slash command form defaults to compressed grid; `ommd context all` handles expansion in CLI
    let report = compute_context_report(all);
    let width = term_width();
    Ok(Some(render_context(&report, all, width)))
}
