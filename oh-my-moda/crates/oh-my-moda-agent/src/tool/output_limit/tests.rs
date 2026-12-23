use super::*;
use serde_json::json;
use std::io::Write;

/// 規則、設定與工具各自對豁免的影響；路徑比對在 `store/tests.rs`。
#[tokio::test]
async fn exemption_needs_context_and_yields_to_rules() {
    let tmp = tempfile::tempdir().unwrap();
    let results = Arc::new(ToolResults::for_session(tmp.path(), "s1"));
    let path = results.save("bash", |f| f.write_all(b"x")).unwrap();
    let args = json!({"path": path});
    let exempt = |rule: RuleDecision, tool: &str| exempts_permission(&rule, tool, &args, tmp.path());
    assert!(!exempt(RuleDecision::Unmatched, "read"), "沒有環境");

    let mut settings = Settings::default();
    let context = |settings: &Settings| OutputContext { settings: Arc::new(settings.clone()), results: Arc::clone(&results) };
    scope(context(&settings), async {
        for tool in ["read", "grep"] {
            assert!(exempt(RuleDecision::Unmatched, tool) && exempt(RuleDecision::Allow("r".into()), tool));
            assert!(!exempt(RuleDecision::Deny("r".into()), tool) && !exempt(RuleDecision::Ask("r".into()), tool));
            assert!(readable_root(tool, tmp.path()).is_some());
        }
        for tool in ["write", "edit", "glob", "bash"] {
            assert!(!exempt(RuleDecision::Unmatched, tool) && readable_root(tool, tmp.path()).is_none(), "{tool}");
        }
    })
    .await;
    settings.permissions_fail_closed = true;
    scope(context(&settings), async { assert!(!exempt(RuleDecision::Unmatched, "read")) }).await;
}
