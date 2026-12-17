//! Unit tests for `ommd context` (REQ-080).

use super::*;

fn make_report(used: u64, history: u64) -> ContextReport {
    ContextReport {
        window: CONTEXT_WINDOW,
        used,
        categories: vec![
            UsageCategory {
                key: "system",
                label: "系統提示詞／工具",
                tokens: 2048,
                color: "\x1b[34m",
            },
            UsageCategory {
                key: "memory",
                label: "記憶／AGENTS.md",
                tokens: 0,
                color: "\x1b[35m",
            },
            UsageCategory {
                key: "history",
                label: "對話歷史",
                tokens: history,
                color: "\x1b[32m",
            },
            UsageCategory {
                key: "other",
                label: "其他",
                tokens: OTHER_TOKENS,
                color: "\x1b[33m",
            },
        ],
        top_items: vec![TopItem {
            name: "對話歷史".to_string(),
            tokens: history,
            category: "history",
            suggestion: "執行 /compact 將對話壓縮為摘要（REQ-009 context-compaction）",
        }],
        all_items: vec![
            AllItem {
                name: "系統提示詞／工具".to_string(),
                tokens: 2048,
                category: "system",
            },
            AllItem {
                name: "對話歷史".to_string(),
                tokens: history,
                category: "history",
            },
        ],
    }
}

#[test]
fn usage_pct_below_threshold() {
    assert_eq!(usage_pct(0, CONTEXT_WINDOW), 0);
    assert_eq!(usage_pct(10_240, CONTEXT_WINDOW), 8);
}

#[test]
fn usage_pct_at_warn_threshold() {
    assert_eq!(usage_pct(102_400, CONTEXT_WINDOW), 80);
}

#[test]
fn usage_pct_over_hundred() {
    assert_eq!(usage_pct(CONTEXT_WINDOW + 5_000, CONTEXT_WINDOW), 103);
}

#[test]
fn usage_bar_length_and_fill() {
    let empty = usage_bar(0);
    assert_eq!(empty.chars().count(), BAR_WIDTH);
    assert!(empty.chars().all(|c| c == '░'));
    let full = usage_bar(100);
    assert_eq!(full.chars().count(), BAR_WIDTH);
    assert!(full.chars().all(|c| c == '█'));
    let half = usage_bar(50);
    assert_eq!(half.chars().count(), BAR_WIDTH);
    let first12: String = half.chars().take(12).collect();
    assert_eq!(first12, "████████████");
    let rest: String = half.chars().skip(12).collect();
    assert!(rest.chars().all(|c| c == '░'));
}

#[test]
fn render_grid_below_80_shows_normal() {
    let report = make_report(10_240, 7_000);
    let out = render_grid(&report, false);
    assert!(out.contains("8%"));
    assert!(out.contains("正常"));
    assert!(out.contains("低於 80% 警告閾值"));
    assert!(!out.contains("⚠"));
}

#[test]
fn render_grid_at_80_shows_warning() {
    let report = make_report(102_400, 100_000);
    let out = render_grid(&report, false);
    assert!(out.contains("80%"));
    assert!(out.contains("接近上限"));
    assert!(out.contains("/compact"));
}

#[test]
fn render_grid_over_100_shows_release_suggestion() {
    let report = make_report(CONTEXT_WINDOW + 5_000, 120_000);
    let out = render_grid(&report, false);
    assert!(out.contains("已超過上線"));
    assert!(out.contains("5000 tokens"));
    assert!(out.contains("/compact"));
}

#[test]
fn render_all_expands_with_details() {
    let report = make_report(10_240, 7_000);
    let default_out = render_grid(&report, false);
    let all_out = render_grid(&report, true);
    assert!(!default_out.contains("逐項明細"));
    assert!(all_out.contains("逐項明細"));
    assert!(all_out.contains("系統提示詞／工具"));
    assert!(all_out.contains("對話歷史"));
}

#[test]
fn render_list_narrow_terminal_no_grid() {
    let report = make_report(10_240, 7_000);
    let out = render_list(&report, false);
    assert!(!out.contains("║"));
    assert!(!out.contains("╔"));
    assert!(out.contains("8%"));
    assert!(out.contains("10240"));
}

#[test]
fn render_chooses_list_under_60_cols() {
    let report = make_report(10_240, 7_000);
    let list = render(&report, false, 59);
    let grid = render(&report, false, 60);
    assert!(!list.contains("║"));
    assert!(grid.contains("║"));
}

#[test]
fn top_items_sorted_descending() {
    let report = make_report(10_240, 7_000);
    assert!(!report.top_items.is_empty());
    let mut prev = u64::MAX;
    for item in &report.top_items {
        assert!(item.tokens <= prev);
        prev = item.tokens;
    }
}

#[test]
fn suggestion_for_known_keys() {
    assert_eq!(
        suggestion_for("history"),
        "執行 /compact 將對話壓縮為摘要（REQ-009 context-compaction）"
    );
    assert_eq!(
        suggestion_for("memory"),
        "執行 /compact 或清理記憶檔案（REQ-008 memory）"
    );
    assert_eq!(
        suggestion_for("system"),
        "縮短系統提示詞或停用未使用的工具（REQ-013 tool-allowlist）"
    );
    assert_eq!(suggestion_for("unknown"), "檢視各類佔用並釋放空間");
}
