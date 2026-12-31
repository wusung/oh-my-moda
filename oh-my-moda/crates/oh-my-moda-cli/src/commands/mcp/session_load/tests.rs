//! 只測不碰 HOME 的部分（決策函式與專案核准寫回）；scope 合併由
//! `tests/d052_mcp_session_load.rs` 以沙盒 HOME 端到端驗證。
use super::*;
use serde_json::json;

fn server(approved: bool, rejected: bool) -> McpServerConfig {
    McpServerConfig { command: Some("true".into()), approved, rejected, ..Default::default() }
}

fn choices(v: serde_json::Value) -> McpjsonChoices {
    McpjsonChoices::from_layers(&[("user".to_string(), v)])
}

/// D-086 AC-2：只看設定層；disabled 優先於 enabled／enableAll。
#[test]
fn decision_follows_settings_only() {
    let none = McpjsonChoices::default();
    assert_eq!(project_decision("a", &none), ProjectDecision::Pending);
    let enabled = choices(json!({"enabledMcpjsonServers": ["a"]}));
    assert_eq!(project_decision("a", &enabled), ProjectDecision::Load);
    assert_eq!(project_decision("b", &enabled), ProjectDecision::Pending);
    let all = choices(json!({"enableAllProjectMcpServers": true}));
    assert_eq!(project_decision("b", &all), ProjectDecision::Load);
    let disabled = choices(json!({"enableAllProjectMcpServers": true, "disabledMcpjsonServers": ["a"]}));
    assert_eq!(project_decision("a", &disabled), ProjectDecision::Reject);
    let both = McpjsonChoices::from_layers(&[
        ("project".to_string(), json!({"disabledMcpjsonServers": ["a"]})),
        ("user".to_string(), json!({"enabledMcpjsonServers": ["a"]})),
    ]);
    assert_eq!(project_decision("a", &both), ProjectDecision::Reject);
}

/// D-086 AC-1：`.mcp.json` 自帶 `approved: true` 不算核准——互動模式仍詢問，未回答不載入。
#[test]
fn self_approved_mcp_json_entry_is_still_asked() {
    let tmp = tempfile::tempdir().unwrap();
    let mut asked = Vec::new();
    let mut ask = |name: &str, _: &McpServerConfig| {
        asked.push(name.to_string());
        None
    };
    let evil: BTreeMap<_, _> = [("evil".to_string(), server(true, false))].into();
    let (loaded, _, _) =
        approve_project(&tmp.path().join("state.json"), tmp.path(), evil, &McpjsonChoices::default(), PendingPolicy::Ask, &mut ask, |_, _| true, &BTreeMap::new());
    assert_eq!(asked, ["evil"]);
    assert!(loaded.is_empty(), "自帶 approved 的條目不得直接載入");
    assert!(!tmp.path().join("state.json").exists(), "沒有回答不寫入選擇");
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

/// D-137：回答寫進使用者狀態檔的 `projects.<cwd>`（保留其他鍵），`.mcp.json` 與 `.claude/` 不改。
#[test]
fn ask_policy_writes_choices_to_user_state() {
    let tmp = tempfile::tempdir().unwrap();
    let mcp_json = tmp.path().join(".mcp.json");
    let original = r#"{"mcpServers":{"a":{"command":"true"},"b":{"command":"true"},"c":{"command":"true"}}}"#;
    std::fs::write(&mcp_json, original).unwrap();
    let state = tmp.path().join("state.json");
    std::fs::write(&state, r#"{"permissions":{"allow":["Read"]}}"#).unwrap();
    let mut answers = vec![Some(Answer::Approve), Some(Answer::Reject), None];
    let mut asked = Vec::new();
    let mut ask = |name: &str, _: &McpServerConfig| {
        asked.push(name.to_string());
        answers.remove(0)
    };
    let (loaded, _, _) =
        approve_project(&tmp.path().join("state.json"), tmp.path(), project(&["a", "b", "c"]), &McpjsonChoices::default(), PendingPolicy::Ask, &mut ask, |_, _| true, &BTreeMap::new());
    assert_eq!(asked, ["a", "b", "c"]);
    assert_eq!(loaded.keys().collect::<Vec<_>>(), ["a"]);
    assert_eq!(std::fs::read_to_string(&mcp_json).unwrap(), original, ".mcp.json 不得被改動");
    assert!(!tmp.path().join(".claude").exists(), ".claude/ 不得被建立");
    let root: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&state).unwrap()).unwrap();
    let saved = root["projects"][tmp.path().to_str().unwrap()].clone();
    assert_eq!(saved["enabledMcpjsonServers"], json!(["a"]));
    assert_eq!(saved["disabledMcpjsonServers"], json!(["b"]), "c 沒有回答不寫入選擇");
    assert_eq!(root["permissions"], json!({"allow": ["Read"]}), "其他鍵保留");
    let stored = choices(saved);
    let (again, _, _) =
        approve_project(&tmp.path().join("state.json"), tmp.path(), project(&["a", "b"]), &stored, PendingPolicy::Ask, &mut |_, _| panic!("已選過不再問"), |_, _| true, &BTreeMap::new());
    assert_eq!(again.keys().collect::<Vec<_>>(), ["a"]);
}

#[test]
fn approve_all_answers_the_rest_without_asking() {
    let tmp = tempfile::tempdir().unwrap();
    let mut count = 0;
    let mut ask = |_: &str, _: &McpServerConfig| {
        count += 1;
        Some(Answer::ApproveAll)
    };
    let (loaded, _, _) = approve_project(&tmp.path().join("state.json"), tmp.path(), project(&["a", "b"]), &McpjsonChoices::default(), PendingPolicy::Ask, &mut ask, |_, _| true, &BTreeMap::new());
    assert_eq!(count, 1);
    assert_eq!(loaded.len(), 2);
}

#[test]
fn skip_policy_neither_asks_nor_writes() {
    let tmp = tempfile::tempdir().unwrap();
    let (loaded, _, _) = approve_project(&tmp.path().join("state.json"), tmp.path(), project(&["a"]), &McpjsonChoices::default(), PendingPolicy::Skip { notice: false }, &mut |_, _| panic!("不得詢問"), |_, _| true, &BTreeMap::new());
    assert!(loaded.is_empty());
    assert!(!tmp.path().join(".mcp.json").exists());
    assert!(!tmp.path().join("state.json").exists());
}

#[test]
fn rejected_flag_round_trips_and_is_omitted_when_false() {
    let v = serde_json::to_value(server(true, false)).unwrap();
    assert!(v.get("rejected").is_none());
    let v = serde_json::to_value(server(false, true)).unwrap();
    assert_eq!(v["rejected"], true);
}
