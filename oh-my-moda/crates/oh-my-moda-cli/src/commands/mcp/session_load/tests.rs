//! 只測不碰 HOME 的部分（決策函式與專案核准寫回）；scope 合併由
//! `tests/d052_mcp_session_load.rs` 以沙盒 HOME 端到端驗證。
use super::*;
use serde_json::json;

fn server(approved: bool, rejected: bool) -> McpServerConfig {
    McpServerConfig { command: Some("true".into()), approved, rejected, ..Default::default() }
}

fn choices(v: serde_json::Value) -> McpjsonChoices {
    McpjsonChoices::from_layers(&[("project".to_string(), v)])
}

#[test]
fn decision_follows_settings_then_stored_choice() {
    let none = McpjsonChoices::default();
    assert_eq!(project_decision("a", &server(false, false), &none), ProjectDecision::Pending);
    assert_eq!(project_decision("a", &server(true, false), &none), ProjectDecision::Load);
    assert_eq!(project_decision("a", &server(false, true), &none), ProjectDecision::Reject);
    let enabled = choices(json!({"enabledMcpjsonServers": ["a"]}));
    assert_eq!(project_decision("a", &server(false, true), &enabled), ProjectDecision::Load);
    assert_eq!(project_decision("b", &server(false, false), &enabled), ProjectDecision::Pending);
    let all = choices(json!({"enableAllProjectMcpServers": true}));
    assert_eq!(project_decision("b", &server(false, false), &all), ProjectDecision::Load);
    let disabled = choices(json!({"enableAllProjectMcpServers": true, "disabledMcpjsonServers": ["a"]}));
    assert_eq!(project_decision("a", &server(true, false), &disabled), ProjectDecision::Reject);
}

#[test]
fn parse_answer_defaults_to_reject() {
    assert_eq!(parse_answer("y\n"), Answer::Approve);
    assert_eq!(parse_answer(" YES "), Answer::Approve);
    assert_eq!(parse_answer("a"), Answer::ApproveAll);
    assert_eq!(parse_answer("all"), Answer::ApproveAll);
    assert_eq!(parse_answer(""), Answer::Reject);
    assert_eq!(parse_answer("n"), Answer::Reject);
    assert_eq!(parse_answer("whatever"), Answer::Reject);
}

fn project(names: &[&str]) -> BTreeMap<String, McpServerConfig> {
    names.iter().map(|n| (n.to_string(), server(false, false))).collect()
}

#[test]
fn ask_policy_writes_choices_back_to_mcp_json() {
    let tmp = tempfile::tempdir().unwrap();
    let mut answers = vec![Some(Answer::Approve), Some(Answer::Reject), None];
    let mut asked = Vec::new();
    let mut ask = |name: &str, _: &McpServerConfig| {
        asked.push(name.to_string());
        answers.remove(0)
    };
    let loaded = approve_project(tmp.path(), project(&["a", "b", "c"]), &McpjsonChoices::default(), PendingPolicy::Ask, &mut ask, |_, _| true);
    assert_eq!(asked, ["a", "b", "c"]);
    assert_eq!(loaded.keys().collect::<Vec<_>>(), ["a"]);
    let saved = super::super::config::load_config(&tmp.path().join(".mcp.json")).unwrap();
    assert!(saved["a"].approved && !saved["a"].rejected);
    assert!(!saved["b"].approved && saved["b"].rejected);
    assert!(!saved["c"].approved && !saved["c"].rejected, "沒有回答不寫入選擇");
    let stored = approve_project(tmp.path(), saved, &McpjsonChoices::default(), PendingPolicy::Ask, &mut |_, _| panic!("已選過不再問"), |n, _| n != "c");
    assert_eq!(stored.keys().collect::<Vec<_>>(), ["a"]);
}

#[test]
fn approve_all_answers_the_rest_without_asking() {
    let tmp = tempfile::tempdir().unwrap();
    let mut count = 0;
    let mut ask = |_: &str, _: &McpServerConfig| {
        count += 1;
        Some(Answer::ApproveAll)
    };
    let loaded = approve_project(tmp.path(), project(&["a", "b"]), &McpjsonChoices::default(), PendingPolicy::Ask, &mut ask, |_, _| true);
    assert_eq!(count, 1);
    assert_eq!(loaded.len(), 2);
}

#[test]
fn skip_policy_neither_asks_nor_writes() {
    let tmp = tempfile::tempdir().unwrap();
    let loaded = approve_project(tmp.path(), project(&["a"]), &McpjsonChoices::default(), PendingPolicy::Skip { notice: false }, &mut |_, _| panic!("不得詢問"), |_, _| true);
    assert!(loaded.is_empty());
    assert!(!tmp.path().join(".mcp.json").exists());
}

#[test]
fn rejected_flag_round_trips_and_is_omitted_when_false() {
    let v = serde_json::to_value(server(true, false)).unwrap();
    assert!(v.get("rejected").is_none());
    let v = serde_json::to_value(server(false, true)).unwrap();
    assert_eq!(v["rejected"], true);
}
