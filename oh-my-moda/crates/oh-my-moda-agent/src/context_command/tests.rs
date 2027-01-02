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
    let out = handle_context_command(false, false).await.expect("context command runs");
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

/// grid_cell::row 依顯示寬度補齊/截斷：中文（全形=2 欄）與 200 個字元的
/// 長字串都不得破壞 62 欄的整行寬度。
#[test]
fn grid_row_always_62_cols() {
    assert_eq!(
        console::measure_text_width(&super::grid_cell::row("中文")),
        62,
        "row('中文') 應為 62 欄"
    );
    let long = "x".repeat(200);
    assert_eq!(
        console::measure_text_width(&super::grid_cell::row(&long)),
        62,
        "row(200 chars) 應被截斷為 62 欄"
    );
}

/// row_center 與 row 一樣保證整行 62 欄，僅對齊方式不同。
#[test]
fn grid_row_center_always_62_cols() {
    assert_eq!(
        console::measure_text_width(&super::grid_cell::row_center("標題")),
        62,
        "row_center('標題') 應為 62 欄"
    );
}

/// console::truncate_str 在全形字跨界時會整字捨去，導致截斷後內容寬度
/// 比目標少 1 欄；fit 需再以空白補齊，使 row 整行仍為 62 欄（全形跨界不內縮右框）。
#[test]
fn grid_row_odd_boundary_fullwidth_still_62_cols() {
    let s = format!("{}{}", "x".repeat(58), "對話歷史"); // 58 + 8 = 66 欄 > 60
    assert_eq!(
        console::measure_text_width(&super::grid_cell::row(&s)),
        62,
        "row(58 x + 全形) 在全形跨界截斷後仍應為 62 欄（fit 會補齊）"
    );
}

/// render_grid 輸出的每一行顯示寬度必須剛好 62 欄（框線、標題、類別、
/// 狀態、建議、逐項明細皆然），涵蓋正常、達 80%、超過 100%、assumed_window
/// 與某類別佔 100%（百分比不得被截斷）的情況；也以 all = true 跑一次。
#[test]
fn render_grid_all_lines_are_62_cols() {
    let scenarios: Vec<ContextReport> = vec![
        make_report(7_000),        // 正常
        make_report(100_224),      // 達 80% 警告
        make_report(130_824),      // 超過 100%
    ]
    .into_iter()
    .chain(std::iter::once({
        let mut r = make_report(7_000);
        r.assumed_window = true;
        r
    }))
    .chain(std::iter::once({
        // 系統類別佔 100%（視窗 = 2048 = system tokens），百分比「100%」不得被截斷。
        let mut r = make_report(0);
        r.window = 2048;
        r.used = 2048;
        r
    }))
    .collect();
    for report in scenarios {
        for all in [false, true] {
            let out = render_grid(&report, all);
            for line in out.lines() {
                assert_eq!(
                    console::measure_text_width(line),
                    62,
                    "render_grid line not 62 cols: {:?}",
                    line
                );
            }
            assert!(out.contains("對話歷史"));
            if report.assumed_window {
                assert!(out.contains(ASSUMED_NOTE));
            }
        }
    }
    // 類別列：│ 之前的子字串顯示寬度皆相等（CJK 不破壞對齊）；百分比不得截斷。
    let report = make_report(7_000);
    let out = render_grid(&report, false);
    let mut bar_widths = Vec::new();
    for line in out.lines() {
        if let Some(idx) = line.find('│') {
            let before = &line[..idx];
            bar_widths.push(console::measure_text_width(before));
            let without_border = line.strip_suffix("║").expect("類別列以 ║ 結尾");
            assert!(
                without_border.trim_end().ends_with("%)"),
                "類別列百分比被截斷：{line:?}"
            );
        }
    }
    assert!(!bar_widths.is_empty());
    let first = bar_widths[0];
    assert!(bar_widths.iter().all(|&w| w == first));
}

/// `/context all` 明細名稱超過 38 欄時不截斷、每行 62 欄、接回完整路徑、數字仍在；
/// 短名稱則名稱與數字同行。
#[test]
fn render_grid_detail_rows_wrapped_no_ellipsis() {
    let long_name = format!("{}{}", "a".repeat(76), "/UNIQUE-TAIL.md"); // 91 字元
    let mut report = make_report(7_000);
    report.all_items = vec![
        AllItem { name: long_name.clone(), tokens: 5000, category: "history" },
        AllItem { name: "短名稱".to_string(), tokens: 100, category: "history" },
    ];
    let out = render_grid(&report, true);
    assert!(!out.contains("…"), "長路徑不得出現省略號：{out}");
    // 每行 62 欄
    for line in out.lines() {
        assert_eq!(
            console::measure_text_width(line),
            62,
            "line not 62 cols: {:?}",
            line
        );
    }
    let rows: Vec<&str> = out.lines().map(|l| l.trim_matches(|c| c == '║' || c == ' ')).collect();
    // 短名稱：名稱與數字同行
    assert!(rows.iter().any(|l| l.starts_with("短名稱") && l.ends_with(" 100")), "{out}");
    // 長名稱：接回各行是完整路徑，數字接在最後一行
    let start = rows.iter().position(|l| l.contains("逐項明細")).unwrap() + 1;
    let end = start + rows[start..].iter().position(|l| l.ends_with(" 5000")).unwrap();
    assert!(end > start, "長路徑應換行：{out}");
    let tail = rows[end].strip_suffix("5000").unwrap().trim_end();
    assert_eq!([&rows[start..end], &[tail]].concat().concat(), long_name);
}

/// 長建議完整保留、換行、不出現省略號 `…`；把換行後的內容接回來，
/// 應能比對到完整建議文字。
#[test]
fn render_grid_long_suggestion_wrapped_no_ellipsis() {
    let suggestion: &str = "這是一個非常長的最佳化建議內容，用來驗證換行行為，絕對不會被省略號截斷，確保使用者能看到完整建議內容";
    let mut report = make_report(7_000);
    report
        .top_items
        .iter_mut()
        .for_each(|i| i.suggestion = suggestion);
    let out = render_grid(&report, false);
    // 輸出處不得出現省略號（類別列 pad_cell(17) 已不再截斷百分比）。
    assert!(!out.contains("…"), "長建議與類別列不得出現省略號：{out}");
    // 收集 `→` 建議區塊：從 `→` 那行開始，到下一個 `•` 或框線為止，
    // 去掉 `║` 與前後空白後相接，應等於完整建議。
    let mut in_suggestion = false;
    let mut joined = String::new();
    for line in out.lines() {
        let inner = line
            .strip_prefix("║")
            .and_then(|s| s.strip_suffix("║"))
            .unwrap_or(line);
        let trimmed = inner.trim();
        if trimmed.starts_with("→") {
            in_suggestion = true;
            joined.push_str(trimmed.trim_start_matches('→').trim_start());
            continue;
        }
        if in_suggestion {
            if trimmed.starts_with("•")
                || trimmed.is_empty()
                || trimmed.starts_with("╚")
                || trimmed.starts_with("╠")
            {
                break;
            }
            joined.push_str(trimmed);
        }
    }
    assert_eq!(joined, suggestion, "完整建議應被保留：{joined} vs {suggestion}");
}

/// 明細與建議項目都換成指定名稱。
fn named_report(name: &str) -> ContextReport {
    let mut report = make_report(7_000);
    report.top_items[0].name = name.to_string();
    report.all_items = vec![AllItem { name: name.to_string(), tokens: 12_345, category: "memory" }];
    report
}

fn assert_fits(out: &str, width: usize) {
    for line in out.lines() {
        assert!(console::measure_text_width(line) <= width, "超過 {width} 欄：{line}");
    }
}

/// 逐項明細各行去掉縮排後接起來。
fn detail_text(out: &str) -> String {
    let detail = out.split("逐項明細：\n").nth(1).unwrap();
    detail.lines().map(str::trim_start).collect()
}

#[test]
fn d374_long_path_wraps_without_losing_text() {
    let path = format!("/home/user/{}/AGENTS.md", "very-long-directory/".repeat(6));
    let out = render_list(&named_report(&format!("project AGENTS.md: {path}")), true, 60);
    assert_fits(&out, 60);
    let detail = detail_text(&out);
    assert!(detail.contains(&path) && detail.contains("12345 tokens"), "{out}");
    let short = render_list(&named_report("AGENTS.md: /a"), true, 60);
    assert!(short.contains("\n    AGENTS.md: /a: 12345 tokens\n"), "{short}");
}

#[test]
fn d374_long_cjk_path_wraps_in_list_mode() {
    let name = format!("/home/user/{}說明.md", "很長的目錄名稱/".repeat(8));
    let out = render_context(&named_report(&name), true, 60);
    assert_fits(&out, 60);
    assert!(detail_text(&out).contains(&name), "{out}");
    assert_fits(&render_context(&named_report(&name), true, 80), 62);
}

#[test]
fn d374_token_count_is_never_split() {
    // 名稱剛好佔滿一行時，數字整段另起一行。
    for len in 40..=120 {
        let out = render_list(&named_report(&"n".repeat(len)), true, 60);
        assert_fits(&out, 60);
        assert!(out.contains("12345 tokens"), "{len}：{out}");
    }
}

#[test]
fn d374_long_top_item_wraps() {
    let out = render_list(&named_report(&"t".repeat(90)), false, 60);
    assert_fits(&out, 60);
    let short = render_list(&named_report("短名稱"), false, 60);
    assert!(short.contains("\n  • 短名稱: 7000 tokens\n"), "{short}");
}
