//! `/context` slash command — context window usage visualization (REQ-080).
//!
//! Displays context window usage by category as a colored grid (default) or
//! list (narrow terminals). Local token counting only — no API requests.
use crate::agent::claude_md_load::load_session;
use crate::agent::Agent;
use crate::claude_md::LoadedFile;
use crate::cli_session_store::SessionStore;
use crate::history::{entry_tokens, HistoryEntry};
use oh_my_moda_config::autocompact_window::ASSUMED_CONTEXT_WINDOW;
use grid_cell::{pad_cell, row, row_center};
use std::cmp::min;
use std::fmt::Write;
use anyhow::Result;

mod grid_cell;

/// Capacity warning threshold (percent).
const WARN_THRESHOLD: u64 = 80;
/// Display width (columns) of the box-drawing grid; narrower terminals
/// degrade to a list (NFR-080-03).
const GRID_WIDTH: u16 = 62;

/// 視窗為假設值時的註明（FR-310-06）。
const ASSUMED_NOTE: &str = "視窗大小為假設值：端點尚未回報";
/// Fallback width when neither `COLUMNS` nor a TTY size is available.
const DEFAULT_WIDTH: u16 = 80;
/// Estimated tokens for the system prompt + built-in tool schemas.
const SYSTEM_PROMPT_TOKENS: u64 = 2048;
/// Estimated per-turn overhead.
const OTHER_TOKENS: u64 = 128;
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
    /// 視窗是否為假設值（端點未回報）；為 true 時在標題下註明。
    assumed_window: bool,
    /// `/compact` 是否已停用（`DISABLE_COMPACT`）。
    compact_disabled: bool,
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
/// `window` 為端點回報的視窗；`None` 時用假設值並註明。
/// `compact_disabled`：`/compact` 已停用，建議中不提它。
/// `memory`：注入的指示檔與其匯入的檔案（REQ-312 FR-312-11）。
fn compute_context_report(
    entries: Vec<HistoryEntry>,
    memory: &[LoadedFile],
    all: bool,
    window: Option<u64>,
    compact_disabled: bool,
) -> ContextReport {
    let history_tokens: u64 = entries.iter().map(|e| entry_tokens(e)).sum();

    let system_tokens = SYSTEM_PROMPT_TOKENS;
    let memory_tokens: u64 = memory.iter().map(|file| file.tokens).sum();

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
            suggestion: suggestion_for(c.key, compact_disabled),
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
        all_items.extend(memory.iter().map(memory_item));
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
        window: window.unwrap_or(ASSUMED_CONTEXT_WINDOW),
        assumed_window: window.is_none(),
        compact_disabled,
        used,
        categories,
        top_items,
        all_items,
    }
}

/// 路徑可能含控制字元，不得送到終端機。
fn memory_item(file: &LoadedFile) -> AllItem {
    let name = format!("{}: {}", file.tag, file.path.display()).replace(char::is_control, "?");
    AllItem { name, tokens: file.tokens, category: "memory" }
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

/// 一類別列：`║` + 顏色 + pad_cell(label, 17) + 重設 + │ + bar + tokens + % + `║`，
/// 內容固定 60 欄（含 `100%`），不會截斷，整行 62 欄。
fn category_row(c: &UsageCategory, window: u64) -> String {
    let c_pct = if window > 0 { c.tokens * 100 / window } else { 0 };
    let bar = usage_bar(c_pct);
    let content = format!(
        " {}{}{} │{} {:>7} ({:>2}%)",
        c.color,
        pad_cell(c.label, 17),
        C_RESET,
        bar,
        c.tokens,
        c_pct
    );
    row(&content)
}

/// `/context all` 逐項明細：名稱過長時換行，token 數一律接在名稱的最後一行。
fn detail_rows(out: &mut String, item: &AllItem) {
    let mut wrapped = String::new();
    push_wrapped(&mut wrapped, &item.name, "", 50); // 60 欄扣掉縮排 2、間隔 1、數字 7
    let mut lines: Vec<&str> = wrapped.lines().collect();
    let last = lines.pop().unwrap_or_default();
    for line in lines {
        let _ = writeln!(out, "{}", row(&format!("  {line}")));
    }
    let name = pad_cell(last, console::measure_text_width(last).max(38));
    let _ = writeln!(out, "{}", row(&format!("  {name} {:>7}", item.tokens)));
}

/// 彩色網格渲染。每一行顯示寬度固定 62 欄（GRID_WIDTH）。
fn render_grid(report: &ContextReport, all: bool) -> String {
    let mut out = String::new();
    let pct = usage_pct(report.used, report.window);
    let remaining = report.window.saturating_sub(report.used);
    let warn = pct >= WARN_THRESHOLD;
    let over = pct >= 100;

    let _ = writeln!(out, "╔════════════════════════════════════════════════════════════╗");
    let title = format!("{} /context — 視窗使用量 ({} tokens){}", C_BOLD, report.window, C_RESET);
    let _ = writeln!(out, "{}", row_center(&title));
    if report.assumed_window {
        let _ = writeln!(out, "{}", row(&format!(" {ASSUMED_NOTE}")));
    }
    let _ = writeln!(out, "╠════════════════════════════════════════════════════════════╣");

    for c in &report.categories {
        let _ = writeln!(out, "{}", category_row(c, report.window));
    }

    let _ = writeln!(out, "╠════════════════════════════════════════════════════════════╣");
    // 已用／剩餘：短固定內容，不換行。
    let _ = writeln!(
        out,
        "{}",
        row(&format!(
            " 已用 {:>8} / {:<8} ({:>2}%)   剩餘 {:<8}",
            report.used, report.window, pct, remaining
        ))
    );
    // 狀態行：顏色文字，不可截斷。先把不含顏色碼的文字以 60 欄換行，
    // 再替每一行加上顏色與重設碼，經過 row 輸出。
    let suggestion = compact_suggestion(report.compact_disabled);
    let status_text = if over {
        format!(
            "⚠ 已超過上限 {} tokens，建議{}",
            report.used.saturating_sub(report.window),
            suggestion
        )
    } else if warn {
        format!(
            "⚠ 接近上限（≥ {}%），建議{}",
            WARN_THRESHOLD, suggestion
        )
    } else {
        "✓ 正常（低於 80% 警告閾值）".to_string()
    };
    let status_color = if over { "\x1b[31m" } else if warn { "\x1b[33m" } else { "\x1b[32m" };
    let mut wrapped = String::new();
    push_wrapped(&mut wrapped, &format!("狀態：{status_text}"), " ", 60);
    for line in wrapped.lines() {
        let _ = writeln!(out, "{}", row(&format!("{}{}{}", status_color, line, C_RESET)));
    }
    let _ = writeln!(out, "╠════════════════════════════════════════════════════════════╣");

    let _ = writeln!(out, "{}", row(" 最佳化建議："));
    for item in &report.top_items {
        let _ = writeln!(
            out,
            "{}",
            row(&format!("  • {}: {} tokens", item.name, item.tokens))
        );
        // 建議同列表模式：第一行 `  • 名稱: N tokens`，下一行起 `    → 建議`，
        // 長建議換行（不截斷），確保使用者看到完整命令。
        let mut wrapped = String::new();
        push_wrapped(&mut wrapped, &format!("→ {}", item.suggestion), "    ", 60);
        for line in wrapped.lines() {
            let _ = writeln!(out, "{}", row(line));
        }
    }
    if report.top_items.is_empty() {
        let _ = writeln!(out, "{}", row("  (尚無可釋放的項目)"));
    }

    if all && !report.all_items.is_empty() {
        let _ = writeln!(out, "╠════════════════════════════════════════════════════════════╣");
        let _ = writeln!(out, "{}", row(" /context all — 逐項明細："));
        for item in &report.all_items {
            detail_rows(&mut out, item);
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

    let _ = writeln!(out, "{} /context — 視窗使用量 ({} tokens){}", C_BOLD, report.window, C_RESET);
    if report.assumed_window {
        push_wrapped(&mut out, ASSUMED_NOTE, "  ", width);
    }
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
    let suggestion = compact_suggestion(report.compact_disabled);
    if over {
        let exceeded = report.used.saturating_sub(report.window);
        push_wrapped(&mut out, &format!("⚠ 已超過上限 {exceeded} tokens，建議{suggestion}"), "  ", width);
    } else if warn {
        push_wrapped(&mut out, &format!("⚠ 接近上限（≥ {WARN_THRESHOLD}%），建議{suggestion}"), "  ", width);
    } else {
        let _ = writeln!(out, "  ✓ 正常（低於 80% 警告閾值）");
    }
    let _ = writeln!(out, "  最佳化建議：");
    for item in &report.top_items {
        list_item(&mut out, "  • ", &item.name, item.tokens, width);
        push_wrapped(&mut out, &format!("→ {}", item.suggestion), "    ", width);
    }
    if all {
        let _ = writeln!(out, "  /context all — 逐項明細：");
        for item in &report.all_items {
            list_item(&mut out, "    ", &item.name, item.tokens, width);
        }
    }
    out
}

/// 列表模式的一項：放得下就是一行；否則名稱換行（續行縮排 4），`N tokens` 接在末行或整段另起一行（D-374）。
/// `prefix` 的顯示寬度為 4。
fn list_item(out: &mut String, prefix: &str, name: &str, tokens: u64, width: usize) {
    const INDENT: &str = "    ";
    let count = format!("{tokens} tokens");
    let line = format!("{prefix}{name}: {count}");
    if console::measure_text_width(&line) <= width {
        let _ = writeln!(out, "{line}");
        return;
    }
    let mut wrapped = String::new();
    push_wrapped(&mut wrapped, &format!("{name}:"), INDENT, width);
    let mut lines: Vec<String> = wrapped.lines().map(str::to_string).collect();
    if let Some(first) = lines.first_mut() {
        first.replace_range(..INDENT.len(), prefix);
    }
    match lines.last_mut() {
        Some(last) if console::measure_text_width(last) + 1 + console::measure_text_width(&count) <= width => {
            last.push(' ');
            last.push_str(&count);
        }
        _ => lines.push(format!("{INDENT}{count}")),
    }
    for line in lines {
        let _ = writeln!(out, "{line}");
    }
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
fn suggestion_for(key: &str, compact_disabled: bool) -> &'static str {
    match key {
        "system" => "縮短系統提示詞或停用未使用的工具（REQ-013 tool-allowlist）",
        "memory" | "history" => compact_suggestion(compact_disabled),
        "other" => "檢查是否有大型工具輸出佔用空間",
        _ => "檢視各類佔用並釋放空間",
    }
}

/// 釋放空間的建議；`/compact` 停用時只提 `/clear`。
fn compact_suggestion(compact_disabled: bool) -> &'static str {
    if compact_disabled {
        "以 /clear 開啟新對話（不保留內容）"
    } else {
        "以 /compact 壓縮對話，或 /clear 開啟新對話（不保留內容）"
    }
}

#[cfg(test)]
mod tests;

/// 目前模型的視窗大小；端點尚未回報時為 `None`。只讀 `model_limits` 的快取，
/// 不發請求（NFR-080-01），`/context` 與狀態列共用。
pub fn known_context_window(agent: &Agent) -> Option<u64> {
    let model_id = agent.model.model_name().unwrap_or_else(|| agent.settings.model_name());
    let endpoint = agent.model.endpoint()?;
    oh_my_moda_model::model_limits::cached_limits(endpoint, agent.settings.wire_model(&model_id)).context_window.map(u64::from)
}

/// `ommd context` (REQ-080): visualize context window usage of the most recent
/// stored session. `all` expands to a per-item breakdown. Local token counting
/// only — no API requests, so the window size is always the assumed one.
pub async fn handle_context_command(all: bool, bare: bool) -> anyhow::Result<Option<String>> {
    let settings = oh_my_moda_config::settings::Settings::load_with_report(false).settings;
    let memory = load_session(bare, &settings).files;
    Ok(Some(context_output(load_recent_history(), &memory, all, None)))
}

/// 互動 `/context`：以目前對話與目前模型計算（D-124：`/clear` 後不得算到前一段對話）。
pub fn agent_context_output(agent: &Agent, all: bool) -> String {
    let entries = agent.history_recorder.as_ref().map(|rec| rec.snapshot()).unwrap_or_default();
    let memory = load_session(agent.bare, &agent.settings).files;
    context_output(entries, &memory, all, known_context_window(agent))
}

fn context_output(entries: Vec<HistoryEntry>, memory: &[LoadedFile], all: bool, window: Option<u64>) -> String {
    render_context(&compute_context_report(entries, memory, all, window, crate::compact::disabled()), all, term_width())
}
