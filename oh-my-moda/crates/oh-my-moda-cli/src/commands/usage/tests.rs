//! Unit tests for `ommd usage` (REQ-081 / FR-081-01～07).

use super::*;
use oh_my_moda_agent::history::HistoryEntry;
use oh_my_moda_model::traits::Usage;

fn user_entry(text: &str) -> HistoryEntry {
    HistoryEntry::User {
        text: text.to_string(),
    }
}

fn assistant_entry(text: &str) -> HistoryEntry {
    HistoryEntry::Assistant {
        text: text.to_string(),
        tool_calls: Vec::new(),
        usage: None,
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
    // 版號寫法與 provider 前綴、家族比對
    assert!(model_price("anthropic/claude-sonnet-4-5").is_some());
    assert!(model_price("moda-opus").is_some());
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

#[test]
fn model_price_table_has_expected_models() {
    let table = model_price_table();
    assert!(table.contains_key("claude-sonnet-4"));
    assert!(table.contains_key("claude-haiku-3.5"));
    assert!(table.contains_key("claude-opus-4.5"));
    assert_eq!(table.len(), 6);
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

/// D-081：assistant 行帶 API usage（3 input / 2 output）→ 統計值相符，非估算。
#[test]
fn d081_stats_uses_api_usage() {
    let entries = vec![
        HistoryEntry::User { text: "hello".to_string() },
        HistoryEntry::Assistant {
            text: "hi".to_string(),
            tool_calls: Vec::new(),
            usage: Some(Usage { input_tokens: 3, output_tokens: 2, stop_reason: None }),
        },
    ];
    let stats = stats_from_history(&entries, "claude-sonnet-4.5");
    assert_eq!(stats.total_input_tokens, 3);
    assert_eq!(stats.total_output_tokens, 2);
    assert!(!stats.estimated);
}

/// D-081：缺 usage 的舊紀錄退回估算並標記 estimated。
#[test]
fn d081_stats_falls_back_to_estimate_when_missing_usage() {
    let entries = vec![
        HistoryEntry::User { text: "abcd".to_string() },
        HistoryEntry::Assistant {
            text: "efgh".to_string(),
            tool_calls: Vec::new(),
            usage: None,
        },
    ];
    let stats = stats_from_history(&entries, "claude-sonnet-4.5");
    assert_eq!(stats.total_input_tokens, estimate_tokens("abcd"));
    assert_eq!(stats.total_output_tokens, estimate_tokens("efgh"));
    assert!(stats.estimated);
}

#[cfg(test)]
mod acceptance;
