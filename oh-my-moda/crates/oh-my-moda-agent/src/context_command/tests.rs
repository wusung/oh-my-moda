//! Unit tests for `context_command` (/context, REQ-080).
//!
//! 驗收條件對應：AC-080-01／02／03／04／05。

use super::*;
use std::env;
use std::fs;

fn make_report(history: u64) -> ContextReport {
    let used = 2048 + history + OTHER_TOKENS;
    ContextReport {
        window: ASSUMED_CONTEXT_WINDOW,
        assumed_window: false,
        compact_disabled: false,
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
            suggestion: compact_suggestion(false),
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
fn usage_pct_edges() {
    assert_eq!(usage_pct(0, ASSUMED_CONTEXT_WINDOW), 0);
    assert_eq!(usage_pct(10_240, ASSUMED_CONTEXT_WINDOW), 8);
    assert_eq!(usage_pct(102_400, ASSUMED_CONTEXT_WINDOW), 80);
    assert_eq!(usage_pct(ASSUMED_CONTEXT_WINDOW + 5_000, ASSUMED_CONTEXT_WINDOW), 103);
    assert_eq!(usage_pct(100, 0), 0);
}

#[test]
fn usage_bar_width_and_fill() {
    let empty = usage_bar(0);
    assert_eq!(empty.chars().count(), BAR_WIDTH);
    assert!(empty.chars().all(|c| c == '░'));
    let full = usage_bar(100);
    assert_eq!(full.chars().count(), BAR_WIDTH);
    assert!(full.chars().all(|c| c == '█'));
    let half = usage_bar(50);
    assert_eq!(half.chars().count(), BAR_WIDTH);
    assert_eq!(half.chars().take(12).collect::<String>(), "████████████");
}

#[test]
fn render_grid_below_80_is_normal() {
    let report = make_report(7_000); // used = 9176 → 7%
    let out = render_grid(&report, false);
    assert!(out.contains("9176 / 128000"));
    assert!(out.contains("( 7%)"));
    assert!(out.contains("正常"));
    assert!(out.contains("低於 80% 警告閾值"));
    assert!(!out.contains("⚠"));
}

#[test]
fn render_grid_at_80_warns_with_compact() {
    let report = make_report(100_224); // used = 102400 → 80%
    let out = render_grid(&report, false);
    assert!(out.contains("102400 / 128000"));
    assert!(out.contains("(80%)"));
    assert!(out.contains("接近上限"));
    assert!(out.contains("/compact"));
    assert!(out.contains("/clear"));
    assert!(!out.contains("/autocompact"));
}

#[test]
fn render_grid_over_100_shows_over_and_release() {
    // AC-080-03：mock 超限時顯示超出量與釋放空間的指令。
    let report = make_report(130_824); // used = 133000 → 103%，超出 5000
    let out = render_grid(&report, false);
    assert!(out.contains("133000 / 128000"));
    assert!(out.contains("(103%)"));
    assert!(out.contains("已超過上限"));
    assert!(out.contains("5000 tokens"));
    assert!(out.contains("/compact"));
    assert!(out.contains("/clear"));
    assert!(!out.contains("/autocompact"));
    assert!(out.contains("剩餘 0"));
}

#[test]
fn render_all_expands_with_token_details() {
    // AC-080-04：all 條目較多，且每條帶 token 數。
    let report = make_report(7_000);
    let default_out = render_grid(&report, false);
    let all_out = render_grid(&report, true);
    assert!(!default_out.contains("逐項明細"));
    assert!(all_out.contains("逐項明細"));
    assert!(all_out.contains("系統提示詞／工具"));
    assert!(all_out.contains("對話歷史"));
    assert!(all_out.contains("2048"));
    assert!(all_out.contains("7000"));
    assert!(all_out.lines().count() > default_out.lines().count());
}

#[test]
fn render_list_narrow_terminal_has_no_grid() {
    // AC-080-05：窄終端不斷行錯亂、無箱型繪圖。
    let report = make_report(7_000);
    let out = render_list(&report, false, 60);
    assert!(!out.contains("║"));
    assert!(!out.contains("╔"));
    assert!(!out.contains("╚"));
    assert!(out.contains("9176"));
    assert!(out.contains("7%"));
}

#[test]
fn render_context_sixty_cols_degrades_to_list() {
    // AC-080-05：60 欄降級為列表；容得下 62 欄網格才顯示網格。
    let report = make_report(7_000);
    assert!(!render_context(&report, false, 60).contains("║"));
    assert!(!render_context(&report, false, 61).contains("║"));
    assert!(render_context(&report, false, 62).contains("║"));
}

#[test]
fn list_lines_fit_sixty_cols() {
    // AC-080-05：列表模式每行顯示寬度 ≤ 60（CJK 2 欄、不計 ANSI），不被終端斷行。
    let out = render_context(&make_report(7_000), true, 60);
    for line in out.lines() {
        assert!(console::measure_text_width(line) <= 60, "too wide: {line}");
    }
    assert!(out.contains("/compact"));
    assert!(out.contains("/clear"));
    assert!(!out.contains("/autocompact"));
    // 斷行在空白處，不切斷英文單字。
    let mut wrapped = String::new();
    push_wrapped(&mut wrapped, "→ 縮短系統提示詞或停用未使用的工具（REQ-013 tool-allowlist）", "    ", 60);
    assert!(wrapped.contains("tool-allowlist）"), "{wrapped}");
    assert!(wrapped.lines().all(|l| console::measure_text_width(l) <= 60));
}

#[test]
fn columns_env_overrides_non_tty_default() {
    // AC-080-05：非 TTY 時 `COLUMNS=60` 生效；COLUMNS 優先於 TTY 寬度。
    assert_eq!(resolve_width(Some("60"), None), 60);
    assert_eq!(resolve_width(Some("60"), Some(120)), 60);
    assert_eq!(resolve_width(None, Some(120)), 120);
    assert_eq!(resolve_width(None, None), 80);
    assert_eq!(resolve_width(Some("abc"), None), 80);
    assert_eq!(resolve_width(Some("0"), Some(100)), 100);
}

#[test]
fn categories_sum_matches_used() {
    // AC-080-01：各類別加總與「已用」一致，百分比與已用／上限一致。
    let report = make_report(7_000);
    let summed: u64 = report.categories.iter().map(|c| c.tokens).sum();
    assert_eq!(summed, report.used);
    assert_eq!(summed, 9176);
}

#[test]
fn top_items_sorted_descending_with_suggestions() {
    // AC-080-02：列出消耗最高者，並給可執行的最佳化建議。
    let report = make_report(7_000);
    assert!(!report.top_items.is_empty());
    let mut prev = u64::MAX;
    for item in &report.top_items {
        assert!(item.tokens <= prev);
        prev = item.tokens;
        assert!(!item.suggestion.is_empty());
    }
}

#[test]
fn suggestion_for_known_keys() {
    for key in ["history", "memory"] {
        assert_eq!(suggestion_for(key, false), "以 /compact 壓縮對話，或 /clear 開啟新對話（不保留內容）");
        assert_eq!(suggestion_for(key, true), "以 /clear 開啟新對話（不保留內容）");
    }
    assert_eq!(
        suggestion_for("system", false),
        "縮短系統提示詞或停用未使用的工具（REQ-013 tool-allowlist）"
    );
    assert_eq!(suggestion_for("unknown", false), "檢視各類佔用並釋放空間");
}

#[tokio::test]
async fn handle_context_command_reads_recent_session() {
    // 端到端：切換 session 目錄，驗證歷史讀取進入報告（AC-080-01）。
    let dir = tempfile::tempdir().expect("build temp dir");
    let prev = env::var("OMMD_SESSIONS_DIR").ok();
    unsafe { env::set_var("OMMD_SESSIONS_DIR", dir.path()) };
    let id = uuid::Uuid::parse_str("11111111-1111-1111-1111-111111111111").expect("uuid");
    fs::write(
        dir.path().join(format!("{id}.json")),
        r#"{"id":"11111111-1111-1111-1111-111111111111","created_unix":1,"last_used_unix":2,"runs":1}"#,
    )
    .expect("write session record");
    let entries = vec![
        HistoryEntry::User {
            text: "你好，這是測試訊息".to_string(),
        },
        HistoryEntry::Assistant {
            thinking: Vec::new(), text: "這是助手的回覆，內容較長一點用來佔用 token".to_string(),
            usage: None,
            tool_calls: vec![],
        },
        HistoryEntry::ToolResult {
            tool_call_id: "tc-1".to_string(),
            content: "工具輸出結果".to_string(),
            is_error: false,
        },
    ];
    let history_tokens: u64 = entries.iter().map(entry_tokens).sum();
    let settings = oh_my_moda_config::settings::Settings::load_with_report(false).settings;
    let memory_tokens: u64 = load_session(false, &settings).files.iter().map(|file| file.tokens).sum();
    let expected_used = history_tokens + memory_tokens + SYSTEM_PROMPT_TOKENS + OTHER_TOKENS;
    let mut jsonl = String::new();
    for e in &entries {
        jsonl.push_str(&serde_json::to_string(e).expect("serialize entry"));
        jsonl.push('\n');
    }
    fs::write(
        dir.path().join(format!("{id}.messages.jsonl")),
        jsonl,
    )
    .expect("write messages");
    let out = handle_context_command(false).await.expect("context command runs");
    let out = out.expect("context output");
    assert!(out.contains("對話歷史"));
    assert!(out.contains("系統提示詞／工具"));
    let assumed = ASSUMED_CONTEXT_WINDOW;
    assert!(out.contains(&format!("{expected_used} / {assumed}")));
    assert!(out.contains("剩餘"));
    if let Some(prev) = prev {
        unsafe { env::set_var("OMMD_SESSIONS_DIR", prev) };
    } else {
        unsafe { env::remove_var("OMMD_SESSIONS_DIR") };
    }
    dir.close().expect("close temp dir");
}

/// FR-310-06：端點回報的視窗直接採用；沒有回報時用 128,000 並註明。
#[test]
fn assumed_window_is_noted_only_when_the_endpoint_did_not_report() {
    for width in [60, 80] {
        let known = render_context(&compute_context_report(Vec::new(), &[], false, Some(1_000_000), false), false, width);
        assert!(known.contains("(1000000 tokens)"), "{known}");
        assert!(!known.contains("假設值"), "{known}");
        let assumed = render_context(&compute_context_report(Vec::new(), &[], false, None, false), false, width);
        assert!(assumed.contains("(128000 tokens)"), "{assumed}");
        assert!(assumed.contains(ASSUMED_NOTE), "{assumed}");
    }
}

/// FR-310-10：`/compact` 停用時，接近上限與超過上限的提示都只建議 `/clear`。
#[test]
fn compact_is_not_suggested_when_disabled() {
    for (history, status) in [(100_224, "接近上限"), (130_824, "已超過上限")] {
        for width in [60, 80] {
            for disabled in [false, true] {
                let mut report = make_report(history);
                report.compact_disabled = disabled;
                report.top_items.iter_mut().for_each(|i| i.suggestion = compact_suggestion(disabled));
                let out = render_context(&report, false, width);
                assert!(out.contains(status) && out.contains("/clear"), "{out}");
                assert_eq!(out.contains("/compact"), !disabled, "{out}");
            }
        }
    }
}

/// AC-080-05：警告與假設值註明在窄終端也不超出寬度。
#[test]
fn list_warnings_fit_narrow_terminals() {
    for history in [100_224, 130_824] {
        let mut report = make_report(history);
        report.assumed_window = true;
        let out = render_context(&report, false, 50);
        for line in out.lines() {
            assert!(console::measure_text_width(line) <= 50, "too wide: {line}");
        }
    }
}
