//! Unit tests for autocompact (REQ-107 / REQ-009).

use super::*;
use oh_my_moda_model::traits::{Generation, ToolCall};
use serde_json::json;

fn mk_gen(text: &str) -> Generation {
    Generation {
        thinking: Vec::new(), usage: None,
        text: text.to_string(),
        tool_calls: Vec::new(),
    }
}

#[test]
fn parse_autocompact_disabled_empty() {
    assert_eq!(parse_autocompact(""), AutocompactConfig::Disabled);
    assert_eq!(parse_autocompact("   "), AutocompactConfig::Disabled);
    assert_eq!(
        parse_autocompact("disabled"),
        AutocompactConfig::Disabled
    );
    assert_eq!(
        parse_autocompact("Disabled"),
        AutocompactConfig::Disabled
    );
}

#[test]
fn parse_autocompact_auto() {
    assert_eq!(parse_autocompact("auto"), AutocompactConfig::Auto);
    assert_eq!(parse_autocompact("Auto"), AutocompactConfig::Auto);
}

#[test]
fn parse_autocompact_tokens() {
    assert_eq!(
        parse_autocompact("tokens:500"),
        AutocompactConfig::Tokens(500)
    );
    assert_eq!(
        parse_autocompact("tokens: 1000"),
        AutocompactConfig::Tokens(1000)
    );
    assert_eq!(parse_autocompact("500"), AutocompactConfig::Tokens(500));
    assert_eq!(parse_autocompact("100000"), AutocompactConfig::Tokens(100_000));
}

#[test]
fn parse_autocompact_invalid() {
    assert_eq!(
        parse_autocompact("abc"),
        AutocompactConfig::Disabled
    );
    assert_eq!(
        parse_autocompact("tokens:abc"),
        AutocompactConfig::Disabled
    );
}

#[test]
fn parse_autocompact_window_formats() {
    // REQ-094：百分比、k 後綴、0 關閉。
    assert_eq!(parse_autocompact("50%"), AutocompactConfig::Percent(50));
    assert_eq!(parse_autocompact("500k"), AutocompactConfig::Tokens(500_000));
    assert_eq!(parse_autocompact("0"), AutocompactConfig::Off);
    assert_eq!(parse_autocompact("101%"), AutocompactConfig::Disabled);
}

#[test]
fn threshold_follows_context_window() {
    // AC-094-02：200K 模型 50% → 100K；600000 → 整個 200K；auto → 整個窗口（REQ-310 FR-310-07）。
    assert_eq!(AutocompactConfig::Percent(50).threshold(200_000), Some(100_000));
    assert_eq!(AutocompactConfig::Tokens(600_000).threshold(200_000), Some(200_000));
    assert_eq!(AutocompactConfig::Auto.threshold(200_000), Some(200_000));
    assert_eq!(AutocompactConfig::Off.threshold(200_000), None);
}

#[test]
fn off_never_compacts_and_flags_full_window() {
    // AC-094-03：0 → 不壓縮；用量達窗口時需提示。
    let mut h: Vec<Generation> = (0..8).map(|i| mk_gen(&format!("msg {}", i))).collect();
    assert!(!apply_with_window(&AutocompactConfig::Off, &mut h, 10).0);
    assert_eq!(h.len(), 8);
    assert!(off_notice_due(&AutocompactConfig::Off, 10, 10));
    assert!(!off_notice_due(&AutocompactConfig::Off, 9, 10));
    assert!(!off_notice_due(&AutocompactConfig::Disabled, 99, 10));
}

#[test]
fn percent_window_compacts_at_threshold() {
    let mut h: Vec<Generation> = (0..8).map(|i| mk_gen(&format!("msg {}", i))).collect();
    let used = history_tokens(&h);
    assert!(!apply_with_window(&AutocompactConfig::Percent(50), &mut h, used * 2 + 2).0);
    assert!(apply_with_window(&AutocompactConfig::Percent(50), &mut h, used * 2).0);
}

#[test]
fn generation_tokens_counts_text() {
    let g = mk_gen("hello world"); // 11 chars -> div_ceil(11,4)=3 + 4 overhead = 7
    assert_eq!(generation_tokens(&g), 7);
}

#[test]
fn history_tokens_sums() {
    let h = vec![mk_gen("hello"), mk_gen("world")];
    // "hello" = div_ceil(5,4)=2+4=6, "world" = 6, total = 12
    assert_eq!(history_tokens(&h), 12);
}

#[test]
fn compress_history_keeps_recent() {
    let h: Vec<Generation> = (0..10).map(|i| mk_gen(&format!("msg {}", i))).collect();
    let (compressed, _, _) = compress_history(&h, 3);
    assert_eq!(compressed.len(), 4); // 1 summary + 3 recent
    assert!(compressed[0].text.contains("context compressed"));
    assert_eq!(compressed[1].text, "msg 7");
    assert_eq!(compressed[3].text, "msg 9");
}

#[test]
fn compress_history_no_op_when_small() {
    let h: Vec<Generation> = (0..3).map(|i| mk_gen(&format!("msg {}", i))).collect();
    let (compressed, _, _) = compress_history(&h, 3);
    assert_eq!(compressed.len(), 3);
    assert_eq!(compressed[0].text, "msg 0");
}

#[test]
fn compress_history_empty() {
    let h: Vec<Generation> = Vec::new();
    let (compressed, _, _) = compress_history(&h, 1);
    assert!(compressed.is_empty());
}

#[test]
fn apply_autocompact_disabled_no_op() {
    let settings = Settings::default(); // context.autocompact == ""
    let mut h: Vec<Generation> = (0..5).map(|i| mk_gen(&format!("msg {}", i))).collect();
    let (changed, _, _) = apply_autocompact(&settings, &mut h);
    assert!(!changed);
    assert_eq!(h.len(), 5);
}

#[test]
fn apply_autocompact_below_threshold_no_op() {
    let mut settings = Settings::default();
    settings.context.autocompact = "tokens:10000".to_string();
    let mut h: Vec<Generation> = (0..3).map(|i| mk_gen(&format!("msg {}", i))).collect();
    let (changed, _, _) = apply_autocompact(&settings, &mut h);
    assert!(!changed);
    assert_eq!(h.len(), 3);
}

#[test]
fn apply_autocompact_above_threshold_compresses() {
    let mut settings = Settings::default();
    settings.context.autocompact = "tokens:10".to_string();
    let mut h: Vec<Generation> = (0..8).map(|i| mk_gen(&format!("msg {}", i))).collect();
    let (changed, _, _) = apply_autocompact(&settings, &mut h);
    assert!(changed);
    assert!(h.len() < 8);
    assert!(h[0].text.contains("context compressed"));
}

#[test]
fn apply_autocompact_reduces_token_count() {
    let mut settings = Settings::default();
    settings.context.autocompact = "tokens:5".to_string();
    let mut h: Vec<Generation> = (0..8).map(|i| mk_gen(&format!("longer message {}", i))).collect();
    let before = history_tokens(&h);
    let (changed, _, _) = apply_autocompact(&settings, &mut h);
    assert!(changed);
    let after = history_tokens(&h);
    assert!(after < before);
}

/// D-205 Redo：自動壓縮回傳實際移除則數與 token 數（不用長度差）。
/// 8 則 × 6 tokens（5 chars → 2 + 4 開銷）= 48；窗口 10 → keep = 2，應移除 6 則、36 tokens。
#[test]
fn autocompact_removed_exact_multi() {
    let mut settings = Settings::default();
    settings.context.autocompact = "tokens:10".to_string();
    let mut h: Vec<Generation> = (0..8).map(|i| mk_gen(&format!("msg {}", i))).collect();
    let (changed, removed, removed_tokens) = apply_autocompact(&settings, &mut h);
    assert!(changed);
    assert_eq!(removed, 6, "實際移除則數應為 6");
    assert_eq!(removed_tokens, 36, "移除 token 數應為 6 × 6");
    assert_eq!(h.len(), 3); // 2 則最近 + 1 摘要
    assert!(h[0].text.contains("context compressed"));
}

/// D-205 Redo：只壓縮 1 則時長度差會錯算為 0，這裡必須回傳 1 則。
#[test]
fn autocompact_removed_exact_one() {
    let h: Vec<Generation> = (0..3).map(|i| mk_gen(&format!("msg {}", i))).collect();
    let (compressed, removed, removed_tokens) = compress_history(&h, 2);
    assert_eq!(removed, 1, "只壓縮 1 則時則數必須是 1，不可為 0");
    assert_eq!(removed_tokens, 6, "msg 0 = 5 chars → 2 tokens + 4 overhead");
    assert_eq!(compressed.len(), 3); // 1 摘要 + 2 則最近
}

/// D-205 Redo：未觸發壓縮時則數與 token 皆為 0。
#[test]
fn autocompact_removed_none_below_threshold() {
    let mut settings = Settings::default();
    settings.context.autocompact = "tokens:1000".to_string();
    let mut h: Vec<Generation> = (0..3).map(|i| mk_gen(&format!("msg {}", i))).collect();
    let (changed, removed, removed_tokens) = apply_autocompact(&settings, &mut h);
    assert!(!changed);
    assert_eq!(removed, 0);
    assert_eq!(removed_tokens, 0);
    assert_eq!(h.len(), 3);
}

#[test]
fn tool_call_tokens_counted() {
    let g = Generation {
        thinking: Vec::new(), usage: None,
        text: "hi".to_string(),
        tool_calls: vec![ToolCall {
            id: "call_1".to_string(),
            name: "bash".to_string(),
            args: json!({"command": "echo hello"}),
        }],
    };
    let t = generation_tokens(&g);
    // "hi" = 2/4=0->0 (chars==0? no, 2 chars, 2/4=0, but estimate_tokens returns 0 for <4 chars)
    // Actually estimate_tokens("hi") = 2.div_ceil(4) = 1. Plus overhead 4 = 5.
    // tool call: id "call_1" = 6/4=2, name "bash" = 4/4=1, args json ~25 chars/4=7, +8 overhead
    assert!(t > 5);
}

#[test]
fn off_full_notice_mentions_available_commands() {
    // D-204：自動壓縮關閉且窗口滿時的提示須指向 /autocompact 或 /clear，不可提示不存在的 /compact。
    assert!(OFF_FULL_NOTICE.contains("/autocompact"));
    assert!(OFF_FULL_NOTICE.contains("/clear"));
    assert!(!OFF_FULL_NOTICE.contains("/compact"));
    assert!(OFF_FULL_NOTICE.contains("不保留對話內容"));
}
