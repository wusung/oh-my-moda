use super::*;

fn user(t: &str) -> HistoryEntry {
    HistoryEntry::User { text: t.to_string() }
}

fn assistant_with(text: &str, usage: Option<Usage>) -> HistoryEntry {
    HistoryEntry::Assistant { text: text.to_string(), usage, tool_calls: Vec::new(), thinking: Vec::new() }
}

fn usage(input: u64, cache_create: u64, cache_read: u64, output: u64) -> Usage {
    Usage {
        input_tokens: input,
        cache_creation_input_tokens: cache_create,
        cache_read_input_tokens: cache_read,
        output_tokens: output,
        api_duration_ms: 0,
        stop_reason: None,
    }
}

#[test]
fn threshold_matches_fr_310_07() {
    // 200K：max(167,000, 140,000)；對照 AC-310-03 的 166,000 不壓縮、168,000 壓縮。
    assert_eq!(threshold(200_000), 167_000);
    // 1M：max(967,000, 700,000)；對照 AC-310-05 的 968,000 壓縮。
    assert_eq!(threshold(1_000_000), 967_000);
    // 128K（假設值）：max(95,000, 89,600)。
    assert_eq!(threshold(128_000), 95_000);
    // 小窗口：70% 較大。
    assert_eq!(threshold(40_000), 28_000);
    assert_eq!(shrink_limit(200_000), threshold(200_000));
}

#[test]
fn measure_without_reported_usage_is_all_estimate() {
    let entries = vec![user("hello"), assistant_with("world", None)];
    let m = measure(&entries, 0, 0);
    assert_eq!(m.actual, m.estimated);
    assert_eq!(m.scale(), 1.0);
}

#[test]
fn zero_input_usage_is_not_a_report() {
    let entries = vec![user("hello"), assistant_with("world", Some(usage(0, 0, 0, 50)))];
    let m = measure(&entries, 0, 0);
    assert_eq!(m.actual, m.estimated);
}

#[test]
fn measure_uses_last_reported_usage_plus_tail() {
    let entries = vec![
        assistant_with("old", Some(usage(9_000, 0, 0, 1))),
        user("u"),
        assistant_with("new", Some(usage(100, 20, 30, 40))),
        user("tail"),
    ];
    let tail = entry_tokens(&user("tail"));
    let m = measure(&entries, 7, 0);
    // 最後回報：100 + 20 + 30 + 40 = 190；之後的 tail 與新增 7。
    assert_eq!(m.actual, 190 + tail + 7);
}

#[test]
fn chinese_history_is_scaled_by_reported_usage() {
    // 中文以字元計估算偏低；回報用量 3,000 token，估算約 1,000。
    let text = "測".repeat(4_000);
    let entries = vec![user(&text), assistant_with("好", Some(usage(3_000, 0, 0, 0)))];
    let m = measure(&entries, 0, 0);
    assert!(m.estimated < 1_100, "estimate {} should be low", m.estimated);
    assert!(m.scale() > 2.5, "scale {} should reflect the reported usage", m.scale());
}

#[test]
fn first_threshold_hit_in_a_turn_is_not_counted() {
    let mut g = ThrashGuard::default();
    assert_eq!(g.on_threshold(), Verdict::Compact);
}

#[test]
fn three_quick_compactions_then_thrashing() {
    // AC-310-20：每次回應都 168,000。第一次之後，每次壓縮後主請求 1 次就又達門檻。
    let mut g = ThrashGuard::default();
    assert_eq!(g.on_threshold(), Verdict::Compact); // 第 1 次壓縮（不計）
    g.compacted();
    g.main_request_sent();
    assert_eq!(g.on_threshold(), Verdict::Compact); // 第 2 次壓縮，計 1
    g.compacted();
    g.main_request_sent();
    assert_eq!(g.on_threshold(), Verdict::Compact); // 第 3 次壓縮，計 2
    g.compacted();
    g.main_request_sent();
    assert_eq!(g.on_threshold(), Verdict::Thrashing); // 計 3 → 停止
}

#[test]
fn control_more_than_three_requests_resets_the_count() {
    // 對照組：壓縮後 4 次主請求才又達門檻 → 不計，每次都壓縮。
    let mut g = ThrashGuard::default();
    assert_eq!(g.on_threshold(), Verdict::Compact);
    for _ in 0..4 {
        g.compacted();
        for _ in 0..4 {
            g.main_request_sent();
        }
        assert_eq!(g.on_threshold(), Verdict::Compact);
    }
}

#[test]
fn control_within_window_but_not_consecutive_resets() {
    // 壓縮後 2 次即滿 → 計 1；之後 4 次才滿 → 歸零。
    let mut g = ThrashGuard::default();
    assert_eq!(g.on_threshold(), Verdict::Compact);
    g.compacted();
    g.main_request_sent();
    g.main_request_sent();
    assert_eq!(g.on_threshold(), Verdict::Compact); // count 1
    g.compacted();
    for _ in 0..4 {
        g.main_request_sent();
    }
    assert_eq!(g.on_threshold(), Verdict::Compact); // 歸零後壓縮
    g.compacted();
    g.main_request_sent();
    assert_eq!(g.on_threshold(), Verdict::Compact); // count 1，不是 2
}

#[test]
fn window_setting_maps_off_auto_and_invalid() {
    // 0／disabled → 關閉（有效視窗為 None）；空字串與無法解析的值 → auto（整個窗口）。
    assert_eq!(effective_window(window_setting("0"), 200_000), None);
    assert_eq!(effective_window(window_setting("disabled"), 200_000), None);
    assert_eq!(effective_window(window_setting(""), 200_000), Some(200_000));
    assert_eq!(effective_window(window_setting("abc"), 200_000), Some(200_000));
    assert_eq!(effective_window(window_setting("50%"), 200_000), Some(100_000));
    assert_eq!(effective_window(window_setting("500k"), 1_000_000), Some(500_000));
}
