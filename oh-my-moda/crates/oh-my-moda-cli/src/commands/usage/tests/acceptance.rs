//! REQ-081 AC-081-01～04 的單元測試（SA-100 Redo）。

use super::super::breakdown::{self, attribute_entries, Attribution, Window};
use super::super::plan::{self, FetchOutcome, LimitWindow, PlanUsage};
use super::super::*;
use oh_my_moda_agent::history::HistoryToolCall;
use oh_my_moda_config::model_pricing::ModelPricing;
use serde_json::json;
use std::io::{Read, Write as _};

fn conversation() -> Vec<HistoryEntry> {
    vec![
        HistoryEntry::User {
            text: "x".repeat(4000),
        },
        HistoryEntry::Assistant {
            thinking: Vec::new(), text: "y".repeat(4000),
            usage: None,
            tool_calls: Vec::new(),
        },
    ]
}

/// AC-081-01：有對話時顯示非零花費、模型名稱與 token 分解。
#[test]
fn ac01_nonzero_cost_with_model_name() {
    let stats = stats_from_history(&conversation(), "claude-sonnet-4.5");
    let out = build_usage_output(Some(&stats), &ModelPricing::default());
    assert!(out.contains("claude-sonnet-4.5:"), "{out}");
    assert!(out.contains("input: 1000 tokens"), "{out}");
    assert!(out.contains("output: 1000 tokens"), "{out}");
    assert!(
        !out.contains("Estimated cost（預估花費）：$0.0000"),
        "{out}"
    );
    assert!(!out.contains("configured rates"), "{out}");
}

/// AC-081-01：未知模型不假造花費，明確說明未計入。
#[test]
fn ac01_unknown_model_states_no_list_price() {
    let stats = stats_from_history(&conversation(), "some-nim-model");
    let out = build_usage_output(Some(&stats), &ModelPricing::default());
    assert!(out.contains("無 list price"), "{out}");
}

/// AC-081-02：modelPricing 0.5 → Estimated cost 為 list price 的 50% 且標註 configured rates。
#[test]
fn ac02_model_pricing_half_and_label() {
    let stats = stats_from_history(&conversation(), "claude-sonnet-4.5");
    let usage = &stats.models["claude-sonnet-4.5"];
    let (list, org) = model_cost("claude-sonnet-4.5", usage, &ModelPricing::default()).unwrap();
    assert!(!org);
    let (half_pricing, _) = ModelPricing::from_value(&json!(0.5));
    let (half, org) = model_cost("claude-sonnet-4.5", usage, &half_pricing).unwrap();
    assert!(org);
    assert!((half - list * 0.5).abs() < 1e-12);
    let out = build_usage_output(Some(&stats), &half_pricing);
    assert!(
        out.contains("at your organization's configured rates"),
        "{out}"
    );
}

/// AC-081-02：modelPricing 以絕對費率指定時可為無 list price 的模型計價。
#[test]
fn ac02_model_pricing_absolute_rates_for_unknown_model() {
    let stats = stats_from_history(&conversation(), "moda-nim");
    let (p, _) = ModelPricing::from_value(&json!({"moda-nim": {"input": 1.0, "output": 1.0}}));
    let (cost, org) = model_cost("moda-nim", &stats.models["moda-nim"], &p).unwrap();
    assert!(org);
    assert!((cost - 2000.0 / 1_000_000.0 * 1.1).abs() < 1e-12);
}

fn snapshot_usage() -> PlanUsage {
    PlanUsage {
        five_hour: Some(LimitWindow {
            utilization: 42.0,
            resets_at: Some("2026-12-20T10:00:00Z".into()),
        }),
        seven_day: Some(LimitWindow {
            utilization: 10.0,
            resets_at: None,
        }),
    }
}

/// AC-081-03：429 且有 30 分鐘內快照 → Showing last-known usage＋快照年齡。
#[test]
fn ac03_rate_limited_with_recent_snapshot() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("usage-snapshot.json");
    let now = 1_000_000;
    plan::save_snapshot(&path, &snapshot_usage(), now - 30 * 60);
    let snap = plan::load_recent_snapshot(&path, now).expect("30 分鐘內快照");
    let failed = FetchOutcome::Failed {
        reason: "HTTP 429（rate limited）".into(),
    };
    let out = plan::render(&failed, Some(&snap), now);
    assert!(out.contains("Showing last-known usage"), "{out}");
    assert!(out.contains("快照年齡 30 分鐘"), "{out}");
    assert!(out.contains("42%"), "{out}");
}

/// AC-081-03：快照超過 60 分鐘不採用；無快照 → 明確錯誤而非空白。
#[test]
fn ac03_rate_limited_without_snapshot_is_explicit_error() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("usage-snapshot.json");
    let now = 1_000_000;
    plan::save_snapshot(&path, &snapshot_usage(), now - 61 * 60);
    assert!(plan::load_recent_snapshot(&path, now).is_none());
    let failed = FetchOutcome::Failed {
        reason: "HTTP 429（rate limited）".into(),
    };
    let out = plan::render(&failed, None, now);
    assert!(out.contains("錯誤"), "{out}");
    assert!(out.contains("429"), "{out}");
    assert!(!out.trim().is_empty());
}

/// 起一個只回一次固定回應的 HTTP stub。
fn stub_server(status: &str, body: &str) -> String {
    let response = format!(
        "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
        body.len()
    );
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    std::thread::spawn(move || {
        if let Ok((mut s, _)) = listener.accept() {
            let mut buf = [0u8; 2048];
            let _ = s.read(&mut buf);
            let _ = s.write_all(response.as_bytes());
        }
    });
    format!("http://{addr}/api/oauth/usage")
}

/// AC-081-03：實際對 stub 端點發請求，429 被辨識為 rate limited。
#[tokio::test]
async fn ac03_fetch_stub_429() {
    let url = stub_server("429 Too Many Requests", "");
    match plan::fetch(&url).await {
        FetchOutcome::Failed { reason } => assert!(reason.contains("429"), "{reason}"),
        other => panic!("expected 429 failure, got {other:?}"),
    }
}

/// FR-081-04：stub 端點 200 → 解析 5 小時／7 天視窗。
#[tokio::test]
async fn fetch_stub_ok_parses_windows() {
    let url = stub_server(
        "200 OK",
        r#"{"five_hour":{"utilization":42.0},"seven_day":{"utilization":10.0}}"#,
    );
    match plan::fetch(&url).await {
        FetchOutcome::Ok(u) => {
            assert_eq!(u.five_hour.unwrap().utilization, 42.0);
            assert_eq!(u.seven_day.unwrap().utilization, 10.0);
        }
        other => panic!("expected ok, got {other:?}"),
    }
}

fn mcp_call(id: &str, name: &str) -> HistoryEntry {
    HistoryEntry::Assistant {
        thinking: Vec::new(), text: String::new(),
        usage: None,
        tool_calls: vec![HistoryToolCall {
            id: id.into(),
            name: name.into(),
            arguments: json!({}),
        }],
    }
}

/// AC-081-04：高用量 MCP server 出現在 breakdown，share ≥10%，並附建議。
#[test]
fn ac04_mcp_server_attributed_with_share() {
    let entries = vec![
        HistoryEntry::User {
            text: "q".repeat(400),
        },
        mcp_call("c1", "mcp__bigdata__query"),
        HistoryEntry::ToolResult {
            tool_call_id: "c1".into(),
            content: "r".repeat(4000),
            is_error: false,
        },
        mcp_call("c2", "mcp__tiny__ping"),
        HistoryEntry::ToolResult {
            tool_call_id: "c2".into(),
            content: "p".repeat(40),
            is_error: false,
        },
    ];
    let mut att = Attribution::default();
    attribute_entries(&entries, &mut att);
    let out = breakdown::render(&att, Window::Day);
    assert!(out.contains("MCP server bigdata"), "{out}");
    assert!(!out.contains("MCP server tiny"), "share <10% 不列出：{out}");
    assert!(out.contains("% share") && out.contains("部分為本地估算"), "{out}");
    assert!(out.contains("Disable MCP server `bigdata`"), "{out}");
}

/// AC-081-04：d／w 切換視窗——7 天前的 session 只在 w 視窗內計入。
#[test]
fn ac04_window_switch_day_vs_week() {
    let dir = tempfile::tempdir().unwrap();
    let old = dir
        .path()
        .join("00000000-0000-0000-0000-000000000001.messages.jsonl");
    let line = serde_json::to_string(&json!({"type": "assistant", "text": "", "tool_calls": [
        {"id": "c1", "name": "mcp__bigdata__query", "arguments": {}}]}))
    .unwrap();
    let result = serde_json::to_string(
        &json!({"type": "tool_result", "tool_call_id": "c1", "content": "r".repeat(400)}),
    )
    .unwrap();
    std::fs::write(&old, format!("{line}\n{result}\n")).unwrap();
    let three_days_later =
        std::time::SystemTime::now() + std::time::Duration::from_secs(3 * 24 * 3600);
    let day = breakdown::collect_window(dir.path(), Window::Day, three_days_later);
    let week = breakdown::collect_window(dir.path(), Window::Week, three_days_later);
    assert!(day.resources.is_empty());
    assert!(week.resources.contains_key("MCP server bigdata"));
    assert_eq!(breakdown::parse_window("d"), Ok(Window::Day));
    assert_eq!(breakdown::parse_window("w"), Ok(Window::Week));
    assert_eq!(breakdown::parse_window("7d"), Ok(Window::Week));
    assert!(breakdown::parse_window("x").is_err());
}

/// 資源歸因：skill／subagent／plugin 名稱對應。
#[test]
fn resource_names_for_skill_subagent_plugin() {
    use breakdown::resource_for_tool;
    assert_eq!(
        resource_for_tool("Task", &json!({})),
        Some("subagents".into())
    );
    assert_eq!(
        resource_for_tool("Skill", &json!({"skill": "pdf"})),
        Some("skill pdf".into())
    );
    assert_eq!(
        resource_for_tool("mcp__plugin_foo_srv__t", &json!({})),
        Some("plugin foo_srv".into())
    );
    assert_eq!(resource_for_tool("Bash", &json!({})), None);
}
