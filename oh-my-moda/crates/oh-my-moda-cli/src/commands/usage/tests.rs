//! Unit tests for `ommd usage` (REQ-081 / FR-081-01～07).

use super::*;
use oh_my_moda_agent::history::{estimate_tokens, HistoryEntry};
use oh_my_moda_config::price_table::{ModelPrice, estimated_cost_usd, model_price};
use oh_my_moda_model::traits::Usage;

fn user_entry(text: &str) -> HistoryEntry {
    HistoryEntry::User {
        text: text.to_string(),
    }
}

fn assistant_entry(text: &str) -> HistoryEntry {
    HistoryEntry::Assistant {
        thinking: Vec::new(), text: text.to_string(),
        usage: None,
        tool_calls: Vec::new(),
    }
}

#[test]
fn stats_from_history_counts_input_output() {
    let entries = vec![user_entry("Hello world"), assistant_entry("Hi there!")];
    let stats = stats_from_history(&entries, "claude-sonnet-4.5");
    assert_eq!(stats.total_input_tokens, estimate_tokens("Hello world"));
    assert_eq!(stats.total_output_tokens, estimate_tokens("Hi there!"));
}

#[test]
fn stats_from_history_empty() {
    let stats = stats_from_history(&[], "claude-sonnet-4.5");
    assert_eq!(stats.total_input_tokens, 0);
    assert_eq!(stats.total_output_tokens, 0);
    assert!(stats.models.is_empty());
}

/// FR-081-11：助手回覆有端點 usage 時，輸入只採端點數字，不重疊使用者輸入估算。
#[test]
fn stats_from_history_uses_endpoint_input_when_usage_present() {
    let entries = vec![
        user_entry("Hello world"), // estimate 3，pending，但會被 endpoint usage 吸收
        HistoryEntry::Assistant {
            thinking: Vec::new(), text: "Hi".to_string(),
            usage: Some(Usage { input_tokens: 1500, output_tokens: 300, ..Default::default() }),
            tool_calls: Vec::new(),
        },
    ];
    let stats = stats_from_history(&entries, "claude-sonnet-4.5");
    assert_eq!(stats.total_input_tokens, 1500);
    assert_eq!(stats.total_output_tokens, 300);
    assert!(!stats.estimated);
}

/// 會話結尾無後續助手回覆（請求中斷）：退回估算並標示 estimated。
#[test]
fn stats_from_history_interrupted_request_is_estimated() {
    let entries = vec![user_entry("Hello world")];
    let stats = stats_from_history(&entries, "claude-sonnet-4.5");
    assert_eq!(stats.total_input_tokens, estimate_tokens("Hello world"));
    assert!(stats.estimated);
}

#[test]
fn estimated_cost_usd_list_price() {
    let usage = ModelUsage {
        input_tokens: 1_000_000,
        output_tokens: 0,
        ..Default::default()
    };
    let price = ModelPrice {
        input_per_million: 10.0,
        ..Default::default()
    };
    // list price: 10.0 × 1.1 (data residency) = 11.0
    let cost = estimated_cost_usd(&usage, price, 1.0);
    assert!((cost - 11.0).abs() < 0.001);
}

#[test]
fn estimated_cost_usd_50_percent_discount() {
    let usage = ModelUsage {
        input_tokens: 1_000_000,
        output_tokens: 0,
        ..Default::default()
    };
    let price = ModelPrice {
        input_per_million: 10.0,
        ..Default::default()
    };
    // 50% discount: 11.0 × 0.5 = 5.5
    let cost = estimated_cost_usd(&usage, price, 0.5);
    assert!((cost - 5.5).abs() < 0.001);
}

#[test]
fn model_price_known_and_unknown() {
    assert!(model_price("claude-sonnet-4").is_some());
    assert!(model_price("claude-haiku-3.5").is_some());
    assert!(model_price("claude-opus-4.5").is_some());
    assert!(model_price("unknown-model-xyz").is_none());
    // 版號寫法與 provider 前綴；不依系列名稱推測（D-238）
    assert!(model_price("anthropic/claude-sonnet-4-5").is_some());
    assert!(model_price("moda-opus").is_none());
}

#[test]
fn plan_breakdown_empty_when_no_resources() {
    let breakdown = plan_breakdown(&[], 0);
    assert!(breakdown.is_empty());
}

#[test]
fn plan_breakdown_share_threshold() {
    let resources = &[("mcp-server-a", 150), ("mcp-server-b", 30), ("mcp-server-c", 20)];
    let breakdown = plan_breakdown(resources, 200);
    // total = 200, shares: a=75%, b=15%, c=10% → all ≥10%
    assert_eq!(breakdown.len(), 3);
    assert_eq!(breakdown[0].name, "mcp-server-a");
    assert!((breakdown[0].share - 75.0).abs() < 0.001);
    assert!((breakdown[1].share - 15.0).abs() < 0.001);
    assert!((breakdown[2].share - 10.0).abs() < 0.001);
}

#[test]
fn plan_breakdown_below_threshold_excluded() {
    let resources = &[("mcp-server-a", 95), ("mcp-server-b", 5)];
    let breakdown = plan_breakdown(resources, 100);
    // total = 100, a=95% (≥10%), b=5% (<10%, excluded)
    assert_eq!(breakdown.len(), 1);
    assert_eq!(breakdown[0].name, "mcp-server-a");
}

/// D-238：快取讀寫逐次計入模型用量與花費，1 小時寫入分開計價。
#[test]
fn stats_from_history_prices_cache_tokens() {
    let reply = |usage| HistoryEntry::Assistant { thinking: Vec::new(), text: "Hi".into(), usage: Some(usage), tool_calls: Vec::new() };
    let cached: Usage = serde_json::from_value(serde_json::json!({
        "input_tokens": 1000, "output_tokens": 100, "cache_read_input_tokens": 5000, "cache_creation_input_tokens": 3000,
        "cache_creation": {"ephemeral_5m_input_tokens": 1000, "ephemeral_1h_input_tokens": 2000}, "stop_reason": null,
    }))
    .unwrap();
    let stats = stats_from_history(&[reply(cached), reply(cached)], "claude-opus-5-6");
    let usage = &stats.models["claude-opus-5-6"];
    assert_eq!((usage.cache_read_tokens, usage.cache_write_tokens, usage.cache_write_1h_tokens), (10_000, 6000, 4000));
    assert_eq!((stats.total_cache_read_tokens, stats.total_cache_write_tokens), (10_000, 6000));
    let (cost, _) = model_cost("claude-opus-5-6", usage, &ModelPricing::default()).unwrap();
    let expected = 2.0 * (1000.0 * 4.0 + 100.0 * 20.0 + 5000.0 * 0.20 + 1000.0 * 5.0 + 2000.0 * 8.0) * 1.1 / 1e6;
    assert!((cost - expected).abs() < 1e-12, "{cost} != {expected}");
}

/// D-324（AC-081-14）：端點沒有回報時紀錄只有耗時，仍以文字估算並標示。
#[test]
fn stats_from_history_estimates_replies_without_tokens() {
    let usage = Some(Usage { api_duration_ms: 1234, ..Default::default() });
    let reply = HistoryEntry::Assistant { thinking: Vec::new(), text: "Hi there!".into(), usage, tool_calls: Vec::new() };
    let stats = stats_from_history(&[user_entry("Hello world"), reply], "claude-sonnet-4.5");
    assert_eq!((stats.total_input_tokens, stats.total_output_tokens, stats.estimated), (3, 3, true));
    assert!(build_usage_section(&stats, &ModelPricing::default()).contains("（部分為本地估算）"));
}

/// FR-081-06：`/usage-credits` 於非互動模式（-p）下不發任何網路請求，僅列印提示。
#[test]
fn usage_credits_print_mode_only_print_hint() {
    let out = usage_credits_output(true);
    assert!(out.contains("非互動模式"));
    assert!(out.contains("不發送任何網路請求"));
    assert!(!out.contains("http"));
    assert!(!out.contains("reqwest"));
}

/// 互動模式下同樣不發請求，僅給出查看/申請額度的指引。
#[test]
fn usage_credits_interactive_mode_only_print_hint() {
    let out = usage_credits_output(false);
    assert!(out.contains("管理超額用量額度"));
    assert!(out.contains("不發送任何網路請求"));
    assert!(!out.contains("http"));
}

/// FR-081-06：`/cost`、`/stats` 是 `/usage` 的別名；`d`／`w` 選視窗。
#[test]
fn slash_aliases_and_window() {
    for name in ["/usage", "/cost", "/stats"] {
        assert_eq!(parse_slash(name), Some(Window::Day));
        assert_eq!(parse_slash(&format!("{name} w")), Some(Window::Week));
        assert_eq!(parse_slash(&format!("{name} all")), Some(Window::Day));
    }
    assert_eq!(parse_slash("/usage-credits"), None);
    assert_eq!(parse_slash("usage"), None);
}

#[cfg(test)]
mod acceptance;
