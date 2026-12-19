//! `ommd insights` — 本機使用模式分析報告（REQ-082 / FR-082-01～06）。
//!
//! 掃描本機會話歷史（僅本機），挑選最多 200 個過往未分析的會話進行分析，過短會話自動略過；
//! 報告輸出為獨立自包含 HTML 檔至 `~/.claude/usage-data/report.html` 並保留帶時間戳副本，
//! 依 `cleanupPeriodDays`（預設 30 天）於啟動時清理逾期檔案。標頭顯示 `analyzed sessions (total total)`。
//! 目前分析為本機啟發式計算，不發計費 API 請求，符合 REQ-082 FR-082-05／AC-082-05（本機啟發式，token 用量不計入 /usage 統計）。

use crate::*;
use chrono::Utc;
use oh_my_moda_agent::cli_session_store::SessionStore;
use oh_my_moda_agent::history::{entry_tokens, read_history, HistoryEntry};
use oh_my_moda_config::settings::Settings;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// 單次執行最多分析的會話數（FR-082-01）。
const MAX_SESSIONS: usize = 200;
/// 過短會話門檻：總 token 低於此值或條目數少於 2 的會話自動略過（FR-082-01）。
const SHORT_SESSION_MIN_TOKENS: u64 = 50;
/// 預設清理週期（天；對應 `checkpoint.cleanup_period_days` / `cleanupPeriodDays`，FR-082-06）。
const DEFAULT_CLEANUP_DAYS: u64 = 30;
/// 使用資料目錄（相對 home）。
const USAGE_DATA_SUBPATH: &str = ".claude/usage-data";
/// 報告檔名（FR-082-02）。
const REPORT_NAME: &str = "report.html";
/// 已分析會話狀態檔名。
const ANALYZED_STATE_NAME: &str = "analyzed-sessions.json";
/// 佔位會話 ID（與 SessionStore 一致，REQ-010，不納入分析）。
const PLACEHOLDER_ID: &str = "00000000-0000-0000-0000-000000000001";

/// 單一會話的分析結果。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub(crate) struct SessionAnalysis {
    pub(crate) id: String,
    pub(crate) theme: String,
    pub(crate) tokens: u64,
    pub(crate) messages: usize,
    pub(crate) friction_points: Vec<String>,
    pub(crate) suggestions: Vec<String>,
    pub(crate) has_tool_calls: bool,
}

/// 完整分析報告。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub(crate) struct InsightsReport {
    pub(crate) analyzed: usize,
    pub(crate) total: usize,
    pub(crate) generated_at: String,
    pub(crate) theme_distribution: BTreeMap<String, usize>,
    pub(crate) friction_points: Vec<String>,
    pub(crate) suggestions: Vec<String>,
    pub(crate) auto_mode_estimate: Option<String>,
    pub(crate) sessions: Vec<SessionAnalysis>,
}

/// `ommd insights` 參數（目前無旗標，保留供未來擴展）。
#[derive(Debug, clap::Args)]
pub(crate) struct InsightsArgs {}

/// 執行 `ommd insights`。
pub(crate) fn run(_args: InsightsArgs) {
    let loaded = Settings::load_with_report(false);
    let cleanup_days = report_retention_days(&loaded.sources);
    let settings = loaded.settings;
    let dir = usage_data_dir();
    let _ = fs::create_dir_all(&dir);
    if let Some(days) = cleanup_days {
        let _ = cleanup_old_reports(&dir, days);
    }

    let analyzed = load_analyzed(&dir);
    let store = SessionStore::with_default_dir();
    let sessions = store.list_sessions();

    let mut total = 0usize;
    let mut new_analyzed: HashSet<String> = analyzed.clone();
    let mut results: Vec<SessionAnalysis> = Vec::new();

    for rec in &sessions {
        if rec.id == PLACEHOLDER_ID {
            continue;
        }
        if analyzed.contains(&rec.id) {
            continue;
        }
        // total 統計所有非佔位、尚未分析的會話，不受已分析數上限（MAX_SESSIONS）截斷（AC-082-04）。
        total += 1;
        if results.len() >= MAX_SESSIONS {
            continue;
        }

        let Ok(id) = uuid::Uuid::parse_str(&rec.id) else {
            continue;
        };
        let path = store.messages_path(&id);
        let Ok(entries) = read_history(&path) else {
            continue;
        };
        if is_short_session(&entries) {
            continue;
        }
        let analysis = analyze_session(&rec.id, &entries);
        results.push(analysis);
        new_analyzed.insert(rec.id.clone());
    }

    if let Err(e) = save_analyzed(&dir, &new_analyzed) {
        eprintln!("ommd insights: 儲存已分析會話狀態失敗：{e}");
        std::process::exit(1);
    }

    let auto_available = auto_mode_available(&settings);
    let report = aggregate(&results, total, auto_available);
    let html = generate_html(&report);

    match write_report(&html, &dir) {
        Ok(()) => {
            println!("ommd insights");
            println!("============");
            println!("分析 {} sessions ({} total)，報告已寫入 {}", report.analyzed, report.total, REPORT_NAME);
            if let Some(est) = &report.auto_mode_estimate {
                println!("{}", est);
            }
        }
        Err(e) => {
            eprintln!("ommd insights: 寫入報告失敗：{e}");
            std::process::exit(1);
        }
    }
}

/// 過短會話判定：條目數少於 2 或總 token 低於門檻（FR-082-01「過短會話自動略過」）。
fn is_short_session(entries: &[HistoryEntry]) -> bool {
    entries.len() < 2
        || entries.iter().map(|e| entry_tokens(e)).sum::<u64>() < SHORT_SESSION_MIN_TOKENS
}

/// 單一會話的啟發式分析：主題、摩擦點、建議（純函式，供測試）。
fn analyze_session(id: &str, entries: &[HistoryEntry]) -> SessionAnalysis {
    let mut tokens = 0u64;
    let mut has_tool_calls = false;
    let mut user_text = String::new();
    for e in entries {
        tokens += entry_tokens(e);
        match e {
            HistoryEntry::User { text } => {
                user_text.push_str(text);
                user_text.push(' ');
            }
            HistoryEntry::Assistant { tool_calls, .. } => {
                if !tool_calls.is_empty() {
                    has_tool_calls = true;
                }
            }
            HistoryEntry::ToolResult { .. } => {}
        }
    }
    let lower = user_text.to_lowercase();
    let theme = if lower.contains("bug") || lower.contains("error") || lower.contains("fail") {
        "除錯".to_string()
    } else if lower.contains("code") || lower.contains("function") || lower.contains("class") {
        "編寫程式碼".to_string()
    } else if lower.contains("write") || lower.contains("email") || lower.contains("document") {
        "撰寫內容".to_string()
    } else if lower.contains("explain") || lower.contains("what") || lower.contains("how") {
        "查詢資訊".to_string()
    } else {
        "其他".to_string()
    };
    let mut friction_points = Vec::new();
    if lower.contains("doesn't work") || lower.contains("not working") || lower.contains("broken") {
        friction_points.push("請求未如預期運作（可能需重新表述）".to_string());
    }
    if has_tool_calls && lower.contains("error") {
        friction_points.push("工具呼叫與錯誤並發，可能產生有 bug 的程式碼".to_string());
    }
    if friction_points.is_empty() && lower.contains("confus") {
        friction_points.push("使用者與模型理解出現偏差".to_string());
    }
    let mut suggestions = Vec::new();
    if has_tool_calls {
        suggestions.push("採用 auto mode 可減少工具呼叫的權限提示次數".to_string());
    }
    if theme == "除錯" {
        suggestions.push("將重複除錯模式壓縮為摘要，降低歷史重複佔用".to_string());
    }
    if suggestions.is_empty() {
        suggestions.push("維持目前工作流，定期執行 /insights 追蹤變化".to_string());
    }
    SessionAnalysis {
        id: id.to_string(),
        theme,
        tokens,
        messages: entries.len(),
        friction_points,
        suggestions,
        has_tool_calls,
    }
}

/// 彙整所有會話分析為報告（純函式，供測試）。
fn aggregate(sessions: &[SessionAnalysis], total: usize, auto_available: bool) -> InsightsReport {
    let mut theme_distribution: BTreeMap<String, usize> = BTreeMap::new();
    let mut friction_points: Vec<String> = Vec::new();
    let mut suggestions: Vec<String> = Vec::new();
    let mut seen_friction: HashSet<String> = HashSet::new();
    let mut seen_suggestions: HashSet<String> = HashSet::new();
    let mut auto_tool_sessions = 0usize;

    for s in sessions {
        *theme_distribution.entry(s.theme.clone()).or_insert(0) += 1;
        if s.has_tool_calls {
            auto_tool_sessions += 1;
        }
        for f in &s.friction_points {
            if seen_friction.insert(f.clone()) {
                friction_points.push(f.clone());
            }
        }
        for sug in &s.suggestions {
            if seen_suggestions.insert(sug.clone()) {
                suggestions.push(sug.clone());
            }
        }
    }

    let auto_mode_estimate = if auto_available && auto_tool_sessions > 0 {
        Some(format!(
            "auto mode 估算：近期約 {} 個涉及工具呼叫的會話，可自動核准相關權限提示（減少手動確認）。",
            auto_tool_sessions
        ))
    } else if auto_available {
        Some("auto mode 已啟用，但近期未偵測到可自動化的權限提示。".to_string())
    } else {
        None
    };

    InsightsReport {
        analyzed: sessions.len(),
        total,
        generated_at: now_iso8601(),
        theme_distribution,
        friction_points,
        suggestions,
        auto_mode_estimate,
        sessions: sessions.to_vec(),
    }
}

/// 產生自包含 HTML 報告（NFR-082-02：無外部資源請求，可離線開啟）。
fn generate_html(report: &InsightsReport) -> String {
    let mut html = String::new();
    html.push_str("<!DOCTYPE html>\n<html lang=\"zh-TW\">\n<head>\n<meta charset=\"UTF-8\">\n<title>ommd insights - 使用模式分析報告</title>\n<style>\nbody { font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, 'Helvetica Neue', Arial, sans-serif; margin: 24px; color: #1a1a1a; }\n h1 { font-size: 20px; border-bottom: 2px solid #e5e5e5; padding-bottom: 8px; }\n h2 { font-size: 16px; margin-top: 24px; color: #0a66c2; }\n .header { font-size: 16px; font-weight: 600; margin: 16px 0; }\n table { border-collapse: collapse; width: 100%; margin: 12px 0; }\n th, td { border: 1px solid #ddd; padding: 6px 10px; text-align: left; font-size: 14px; }\n th { background: #f6f8fa; }\n ul { padding-left: 20px; }\n li { margin: 4px 0; }\n .note { color: #666; font-size: 13px; margin-top: 16px; }\n</style>\n</head>\n<body>\n");
    html.push_str("<h1>ommd insights — 使用模式分析報告</h1>\n");
    html.push_str(&format!(
        "<div class=\"header\">{analyzed} sessions ({total} total)</div>\n",
        analyzed = report.analyzed,
        total = report.total
    ));
    html.push_str("<h2>工作主題分佈</h2>\n<table>\n<tr><th>主題</th><th>會話數</th></tr>\n");
    if report.theme_distribution.is_empty() {
        html.push_str("<tr><td>(無可用資料)</td><td>0</td></tr>\n");
    }
    for (theme, count) in &report.theme_distribution {
        html.push_str(&format!("<tr><td>{}</td><td>{}</td></tr>\n", escape_html(theme), count));
    }
    html.push_str("</table>\n");
    html.push_str("<h2>摩擦點</h2>\n");
    if report.friction_points.is_empty() {
        html.push_str("<p>未偵測到顯著的摩擦點。</p>\n");
    } else {
        html.push_str("<ul>\n");
        for f in &report.friction_points {
            html.push_str(&format!("<li>{}</li>\n", escape_html(f)));
        }
        html.push_str("</ul>\n");
    }
    html.push_str("<h2>可行建議</h2>\n");
    if report.suggestions.is_empty() {
        html.push_str("<p>暫無建議。</p>\n");
    } else {
        html.push_str("<ul>\n");
        for sug in &report.suggestions {
            html.push_str(&format!("<li>{}</li>\n", escape_html(sug)));
        }
        html.push_str("</ul>\n");
    }
    if let Some(est) = &report.auto_mode_estimate {
        html.push_str("<h2>Auto mode 估算</h2>\n");
        html.push_str(&format!("<p>{}</p>\n", escape_html(est)));
    }
    html.push_str(&format!(
        "<p class=\"note\">本報告僅使用本機會話資料，HTML 為自包含檔案，可離線開啟。報告寫入 `~/.claude/usage-data/report.html`，逾期檔案依 `cleanupPeriodDays`（預設 30 天）清理。產生於 {}</p>\n",
        report.generated_at
    ));
    html.push_str("</body>\n</html>\n");
    html
}

/// 使用資料目錄：`OMMD_USAGE_DATA_DIR` 若設定則優先，否則 `~/.claude/usage-data`。
fn usage_data_dir() -> PathBuf {
    if let Ok(d) = std::env::var("OMMD_USAGE_DATA_DIR") {
        if !d.is_empty() {
            return PathBuf::from(d);
        }
    }
    dirs::home_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join(USAGE_DATA_SUBPATH)
}

/// 寫入報告：覆寫 `report.html` 並保留帶時間戳副本（FR-082-02 / AC-082-02）。
fn write_report(html: &str, dir: &Path) -> std::io::Result<()> {
    let report_path = dir.join(REPORT_NAME);
    fs::write(&report_path, html)?;
    let ts = now_timestamp();
    let copy_path = dir.join(format!("report-{}.html", ts));
    fs::write(&copy_path, html)?;
    Ok(())
}

/// 報告保留天數：讀頂層 `cleanupPeriodDays`（REQ-176 `retention::resolve`，未設預設 30，FR-082-06）。
/// 不可沿用 `checkpoint.cleanup_period_days`：缺 `checkpoint` 區段時為 0，會把上一次的副本當逾期刪掉（AC-082-02）。
/// 無法安全判定或值不合法 → `None`（不清理）。
fn report_retention_days(sources: &[oh_my_moda_config::settings::SettingsSource]) -> Option<u64> {
    use oh_my_moda_config::retention::{resolve, Retention};
    match resolve(sources) {
        Ok(Retention::Days(days)) if days >= 1 => Some(days),
        _ => None,
    }
}

/// 清理逾期報告檔（超過 `days` 天，依 mtime，FR-082-06 / AC-082-03）。`days == 0` 不清理。
fn cleanup_old_reports(dir: &Path, days: u64) -> std::io::Result<()> {
    if days == 0 || !dir.exists() {
        return Ok(());
    }
    let cutoff = SystemTime::now() - std::time::Duration::from_secs(days * 86400);
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            let is_report_copy = path
                .file_name()
                .and_then(|n| n.to_str())
                .map(|n| n.starts_with("report-") && n.ends_with(".html"))
                .unwrap_or(false);
            if path.is_file() && is_report_copy {
                if let Ok(meta) = path.metadata() {
                    if let Ok(mtime) = meta.modified() {
                        if mtime < cutoff {
                            let _ = fs::remove_file(&path);
                        }
                    }
                }
            }
        }
    }
    Ok(())
}

/// 載入已分析會話集合。
fn load_analyzed(dir: &Path) -> HashSet<String> {
    let path = dir.join(ANALYZED_STATE_NAME);
    let content = match fs::read_to_string(&path) {
        Ok(c) => c,
        Err(_) => return HashSet::new(),
    };
    serde_json::from_str::<Vec<String>>(&content).unwrap_or_default().into_iter().collect()
}

/// 儲存已分析會話集合。
fn save_analyzed(dir: &Path, analyzed: &HashSet<String>) -> std::io::Result<()> {
    let path = dir.join(ANALYZED_STATE_NAME);
    let mut v: Vec<String> = analyzed.iter().cloned().collect();
    v.sort();
    fs::write(&path, serde_json::to_string_pretty(&v).unwrap_or_default())
}

/// auto mode 是否可用（settings 有 autoMode 規則）。
fn auto_mode_available(settings: &Settings) -> bool {
    let am = &settings.auto_mode;
    am.environment.is_some()
        || am.allow.is_some()
        || am.soft_deny.is_some()
        || am.hard_deny.is_some()
}

/// 目前時間的 ISO-8601 字串。
fn now_iso8601() -> String {
    Utc::now().to_rfc3339()
}

/// 檔名用時間戳（YYYYMMDDTHHMMSSZ）。
fn now_timestamp() -> String {
    Utc::now().format("%Y%m%dT%H%M%S%.6f").to_string()
}

/// HTML 轉義。
fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[cfg(test)]
mod tests;
