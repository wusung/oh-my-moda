use super::*;
use crate::history::HistoryEntry;

fn user_entry(text: &str) -> HistoryEntry {
    HistoryEntry::User { text: text.to_string() }
}

fn assistant_entry(text: &str) -> HistoryEntry {
    HistoryEntry::Assistant { thinking: Vec::new(), text: text.to_string(), usage: None, tool_calls: Vec::new() }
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

#[test]
fn estimated_cost_usd_list_price() {
    let usage = ModelUsage { input_tokens: 1_000_000, output_tokens: 0, ..Default::default() };
    let price = ModelPrice { input_per_million: 10.0, ..Default::default() };
    let cost = estimated_cost_usd(&usage, price, 1.0);
    assert!((cost - 11.0).abs() < 0.001);
}

#[test]
fn estimated_cost_usd_50_percent_discount() {
    let usage = ModelUsage { input_tokens: 1_000_000, output_tokens: 0, ..Default::default() };
    let price = ModelPrice { input_per_million: 10.0, ..Default::default() };
    let cost = estimated_cost_usd(&usage, price, 0.5);
    assert!((cost - 5.5).abs() < 0.001);
}

#[test]
fn model_price_known_and_unknown() {
    assert!(model_price("claude-sonnet-4").is_some());
    assert!(model_price("claude-haiku-3.5").is_some());
    assert!(model_price("claude-opus-4.5").is_some());
    assert!(model_price("unknown-model-xyz").is_none());
    assert!(model_price("anthropic/claude-sonnet-4-5").is_some());
    assert!(model_price("moda-opus").is_some());
}

#[test]
fn usage_credits_print_mode_only_print_hint() {
    let out = usage_credits_output(true);
    assert!(out.contains("非互動模式"));
    assert!(out.contains("不發送任何網路請求"));
    assert!(!out.contains("http"));
    assert!(!out.contains("reqwest"));
}
