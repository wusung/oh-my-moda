use super::*;
use super::tests::MockModel;

use oh_my_moda_config::settings::{PermissionMode, Settings};
use serde_json::json;
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;

// --- REQ-246: webFetchAllowRulesSkipAsk 权限閘門 ---

fn skip_ask_settings(skip_ask: bool, allow: Vec<&str>) -> Arc<Settings> {
    let mut s = Settings::default();
    s.permissions.mode = PermissionMode::Manual;
    s.permissions.web_fetch_allow_rules_skip_ask = skip_ask;
    s.permissions.allow = allow.into_iter().map(String::from).collect();
    Arc::new(s)
}

/// 與 tests.rs 相同的斷言輔助（skip_ask 模組現隸屬 loop_，super 不再包含 tests.rs）。
fn gate_requires_prompt(g: &ToolPermission) -> bool {
    matches!(g, ToolPermission::NeedsPrompt(_))
}
fn gate_is_allow(g: &ToolPermission) -> bool {
    matches!(g, ToolPermission::Allow)
}
fn gate_is_deny(g: &ToolPermission) -> bool {
    matches!(g, ToolPermission::Deny(_))
}

#[tokio::test]
async fn web_fetch_skip_ask_allows_when_url_matches_allow_rule() {
    // REQ-246-01/02：skip_ask=true 且 URL 符合 allow 規則 → 直接放行，不提示
    let settings = skip_ask_settings(true, vec!["WebFetch(*)"]);
    let mock_model = MockModel {
        responses: vec![Generation {
            usage: None,
            text: "ok".to_string(),
            tool_calls: Vec::new(),
        }],
        call_count: AtomicUsize::new(0),
    };
    let mut loop_ = AgenticLoop::new(Arc::new(mock_model), HashMap::new(), settings);
    assert!(gate_is_allow(&loop_.permission_gate(
        "webfetch",
        &json!({ "url": "https://example.org/page" }),
    )));
}

#[tokio::test]
async fn web_fetch_skip_ask_does_not_skip_when_url_not_in_allow_list() {
    // REQ-246-03：skip_ask=true 但 URL 不在 allow 清單 → 依既有權限模式（Manual → Prompt）
    let settings = skip_ask_settings(true, vec![]);
    let mock_model = MockModel {
        responses: vec![Generation {
            usage: None,
            text: "ok".to_string(),
            tool_calls: Vec::new(),
        }],
        call_count: AtomicUsize::new(0),
    };
    let mut loop_ = AgenticLoop::new(Arc::new(mock_model), HashMap::new(), settings);
    assert!(gate_requires_prompt(&loop_.permission_gate(
        "webfetch",
        &json!({ "url": "https://other-site.org/page" }),
    )));
}

#[tokio::test]
async fn web_fetch_skip_ask_false_respects_normal_mode() {
    // skip_ask=false → 不跳過提示，Manual 模式下 webfetch 需 Prompt
    let settings = skip_ask_settings(false, vec!["WebFetch(example.org *)"]);
    let mock_model = MockModel {
        responses: vec![Generation {
            usage: None,
            text: "ok".to_string(),
            tool_calls: Vec::new(),
        }],
        call_count: AtomicUsize::new(0),
    };
    let mut loop_ = AgenticLoop::new(Arc::new(mock_model), HashMap::new(), settings);
    assert!(gate_requires_prompt(&loop_.permission_gate(
        "webfetch",
        &json!({ "url": "https://example.org/page" }),
    )));
}

#[tokio::test]
async fn web_fetch_skip_ask_allows_when_no_rules_and_auto_mode() {
    // skip_ask=true、無規則、Auto 模式 → 正常放行（不受 skip_ask 影響，因為未命中 allow）
    let mut s = Settings::default();
    s.permissions.mode = PermissionMode::Auto;
    s.permissions.web_fetch_allow_rules_skip_ask = true;
    let settings = Arc::new(s);
    let mock_model = MockModel {
        responses: vec![Generation {
            usage: None,
            text: "ok".to_string(),
            tool_calls: Vec::new(),
        }],
        call_count: AtomicUsize::new(0),
    };
    let mut loop_ = AgenticLoop::new(Arc::new(mock_model), HashMap::new(), settings);
    assert!(gate_is_allow(&loop_.permission_gate(
        "webfetch",
        &json!({ "url": "https://any-site.org/page" }),
    )));
}

#[tokio::test]
async fn web_fetch_skip_ask_allow_wins_over_ask_rule() {
    // REQ-246 FR-246-02：skip_ask=true，URL 同時命中 ask 與 allow 規則 → 仍直接放行，不
    // 得因 ask 規則（例如 WebFetch(*) 對所有網站詢問）而彈出權限提示。
    let mut s = skip_ask_settings(true, vec!["WebFetch(*)"]);
    Arc::get_mut(&mut s).unwrap().permissions.ask = vec!["WebFetch(*)".to_string()];
    let mock_model = MockModel {
        responses: vec![Generation {
            usage: None,
            text: "ok".to_string(),
            tool_calls: Vec::new(),
        }],
        call_count: AtomicUsize::new(0),
    };
    let mut loop_ = AgenticLoop::new(Arc::new(mock_model), HashMap::new(), s);
    assert!(gate_is_allow(&loop_.permission_gate(
        "webfetch",
        &json!({ "url": "https://example.org/page" }),
    )));
}
