//! `/context` slash command — context window usage visualization (REQ-080).
//!
//! Displays context window usage by category as a colored grid (default) or
//! list (narrow terminals). Local token counting only — no API requests.
use crate::cli_session_store::SessionStore;
use crate::history::{entry_tokens, estimate_tokens, HistoryEntry};
use oh_my_moda_config::autocompact_window::ASSUMED_CONTEXT_WINDOW;
use std::cmp::min;
use std::fmt::Write;
use anyhow::Result;

/// Capacity warning threshold (percent).
const WARN_THRESHOLD: u64 = 80;
/// Display width (columns) of the box-drawing grid; narrower terminals
/// degrade to a list (NFR-080-03).
const GRID_WIDTH: u16 = 62;

/// 取得 /context 的視窗大小：優先已快取的模型上限（與
/// `oh-my-moda-cli/src/statusline.rs` 第 73～79 行相同邏輯），未快取時
/// 用預設窗口並標記為假設值。不發任何網路請求（NFR-080-01：`/context`
/// 不得呼叫 `Model::context_window().await`；快取由 `limits_for`
/// 非同步填入）。
/// 回傳 `(視窗大小 tokens, 是否為假設值)`，供 grid 與 list 兩種輸出共用，
/// 不寫兩份。切換模型後會用新模型的端點／模型名重新解析。
pub fn resolve_context_window(endpoint: Option<&str>, model_id: Option<&str>) -> (u64, bool) {
    let cached = endpoint
        .and_then(|e| model_id.map(|m| (e, m)))
        .and_then(|(e, m)| {
            oh_my_moda_model::model_limits::cached_limits(e, m).context_window.map(|w| w as u64)
        });
    match cached {
        Some(w) => (w, false),
        None => (ASSUMED_CONTEXT_WINDOW, true),
    }
}
/// Fallback width when neither `COLUMNS` nor a TTY size is available.
const DEFAULT_WIDTH: u16 = 80;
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
    /// 視窗是否為假設值（端點未回報時用 128,000）。為 true 時標題旁註明。
    assumed_window: bool,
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

/// Compute context usage report from the given session history.
/// `window` 為已解析的視窗大小（已快取上限，或預設 128,000）；
/// `assumed` 表示是否為未回報時的假設值。
fn compute_context_report(
    entries: Vec<HistoryEntry>,
    all: bool,
    window: u64,
    assumed: bool,
) -> ContextReport {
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
                HistoryEntry::ToolResult { is_error, .. } => format!("工具結果 #{}{}", i + 1, if *is_error { "（錯誤）" } else { "" }),
                HistoryEntry::Injected { .. } => format!("技能內容 #{}", i + 1),
            };
            all_items.push(AllItem {
                name,
                tokens: t,
                category: "history",
            });
        }
    }

    ContextReport {
        window,
        assumed_window: assumed,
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
    crate::history::read_active_history(&path).map(|a| a.sent()).unwrap_or_default()
}

/// 嘗試從目前目錄讀取 AGENTS.md，回傳其估算 token 數；讀不到則回 0。
fn memory_tokens() -> u64 {
    match std::fs::read_to_string(MEMORY_FILE) {
        Ok(content) => estimate_tokens(&content),
        Err(_) => 0,
    }
}

/// 終端寬度（欄）。優先序：`COLUMNS` 環境變數（明示覆寫）→ TTY 實際寬度 →
/// 非 TTY 預設 80。`console::Term::size()` 在非 TTY 時固定回 79 且不讀
/// `COLUMNS`，會讓 `COLUMNS=60 ommd context all > file` 仍輸出網格（AC-080-05）。
fn term_width() -> u16 {
    let env = std::env::var("COLUMNS").ok();
    let tty = console::Term::stdout().size_checked().map(|(_, w)| w);
    resolve_width(env.as_deref(), tty)
}

/// 由 `COLUMNS` 值與 TTY 寬度決定輸出寬度（純函式，便於測試）。
fn resolve_width(columns: Option<&str>, tty: Option<u16>) -> u16 {
    columns
        .and_then(|v| v.trim().parse::<u16>().ok())
        .filter(|n| *n > 0)
        .or(tty.filter(|n| *n > 0))
        .unwrap_or(DEFAULT_WIDTH)
        .max(20)
}

/// 渲染完整輸出；寬度不足時降級為列表（NFR-080-03）。
fn render_context(report: &ContextReport, all: bool, width: u16) -> String {
    // AC-080-05：寬度容不下 62 欄網格（含 60 欄）時降級為列表。
    if width < GRID_WIDTH {
        return render_list(report, all, usize::from(width));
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
    let window_label = if report.assumed_window {
        format!("{} tokens，假設值：端點尚未回報", report.window)
    } else {
        report.window.to_string()
    };
    let _ = writeln!(
        out,
        "║{:^62}║",
        format!("{} /context — 視窗使用量 ({}){}", C_BOLD, window_label, C_RESET)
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
    let suggestion = compact_suggestion();
    let status = if over {
        format!(
            "{}⚠ 已超過上限 {} tokens，{} {}",
            status_color,
            report.used.saturating_sub(report.window),
            suggestion,
            C_RESET
        )
    } else if warn {
        format!(
            "{}⚠ 接近上限（≥ {}%），{} {}",
            status_color, WARN_THRESHOLD, suggestion, C_RESET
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

/// 列表模式渲染（終端寬度 < 網格寬度）；每行顯示寬度不超過 `width`。
fn render_list(report: &ContextReport, all: bool, width: usize) -> String {
    let mut out = String::new();
    let pct = usage_pct(report.used, report.window);
    let remaining = report.window.saturating_sub(report.used);
    let warn = pct >= WARN_THRESHOLD;
    let over = pct >= 100;

    let window_label = if report.assumed_window {
        format!("{} tokens，假設值：端點尚未回報", report.window)
    } else {
        report.window.to_string()
    };
    let _ = writeln!(
        out,
        "{} /context — 視窗使用量 ({}){}",
        C_BOLD, window_label, C_RESET
    );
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
    let suggestion = compact_suggestion();
    if over {
        let _ = writeln!(
            out,
            "  ⚠ 已超過上限 {} tokens，{}",
            report.used.saturating_sub(report.window), suggestion
        );
    } else if warn {
        let _ = writeln!(
            out,
            "  ⚠ 接近上限（≥ {}%），{}",
            WARN_THRESHOLD, suggestion
        );
    } else {
        let _ = writeln!(out, "  ✓ 正常（低於 80% 警告閾值）");
    }
    let _ = writeln!(out, "  最佳化建議：");
    for item in &report.top_items {
        let _ = writeln!(out, "  • {}: {} tokens", item.name, item.tokens);
        push_wrapped(&mut out, &format!("→ {}", item.suggestion), "    ", width);
    }
    if all {
        let _ = writeln!(out, "  /context all — 逐項明細：");
        for item in &report.all_items {
            let _ = writeln!(out, "    {}: {} tokens", item.name, item.tokens);
        }
    }
    out
}

/// 依顯示寬度（CJK 算 2 欄、ANSI 不計）換行附加 `text`，每行前綴 `indent`，
/// 確保列表模式不超出終端寬度而被終端強制斷行（AC-080-05）。
fn push_wrapped(out: &mut String, text: &str, indent: &str, width: usize) {
    let room = width.saturating_sub(console::measure_text_width(indent)).max(10);
    let mut line = String::new();
    for ch in text.chars() {
        line.push(ch);
        if console::measure_text_width(&line) <= room {
            continue;
        }
        // 超出：優先在最後一個空白斷行（不切斷英文單字），否則斷在此字元前。
        let cut = match line.trim_end().rfind(' ') {
            Some(i) if i > 0 => i,
            _ => line.len() - ch.len_utf8(),
        };
        let rest = line.split_off(cut);
        let _ = writeln!(out, "{indent}{}", line.trim_end());
        line = rest.trim_start().to_string();
    }
    if !line.trim().is_empty() {
        let _ = writeln!(out, "{indent}{}", line.trim_end());
    }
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
        "memory" => compact_suggestion(),
        "history" => compact_suggestion(),
        "other" => "檢查是否有大型工具輸出佔用空間",
        _ => "檢視各類佔用並釋放空間",
    }
}

/// 壓縮對話的建議文字（裁決 4：`/context` 的窗口提示）。
/// `DISABLE_COMPACT` 設定時只能 `/clear` 開啟新對話（不保留內容）；
/// 否則建議以 `/compact` 壓縮對話，或 `/clear` 開啟新對話。
fn compact_suggestion() -> &'static str {
    if std::env::var_os("DISABLE_COMPACT").is_some() {
        "或 /clear 開啟新對話（不保留內容）"
    } else {
        "建議以 /compact 壓縮對話，或 /clear 開啟新對話（不保留內容）"
    }
}

#[cfg(test)]
mod tests;

/// Handle the /context command (REQ-080): visualize context window usage
/// as a colored grid (default) or list (narrow terminals). `all` expands
/// to a per-item breakdown. Local token counting only — no API requests.
/// Uses the most recent stored session (`ommd context`).
pub async fn handle_context_command(all: bool) -> anyhow::Result<Option<String>> {
    Ok(Some(context_output(load_recent_history(), all, None, None)))
}

/// D-124：互動 `/context` 以目前對話計算；`/clear` 後不得算到前一段對話。
/// `endpoint`/`model_id` 用來解析視窗大小（已快取的模型上限，未快取時
/// 128,000 並標記為假設值）。傳 None 時一律用假設值。
pub fn context_output(
    entries: Vec<HistoryEntry>,
    all: bool,
    endpoint: Option<&str>,
    model_id: Option<&str>,
) -> String {
    let (window, assumed) = resolve_context_window(endpoint, model_id);
    render_context(&compute_context_report(entries, all, window, assumed), all, term_width())
}
