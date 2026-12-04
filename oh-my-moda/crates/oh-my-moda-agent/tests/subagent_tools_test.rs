//! Integration tests for REQ-006 (Subagents):
//! FR-001 (--agent), FR-002 (--agents), FR-003 (background subagent execution),
//! FR-004 (message passing), FR-005 (lifecycle management).

use oh_my_moda_agent::agent::Agent;
use oh_my_moda_agent::subagent::{IsolationMode, SubAgentStatus};
use oh_my_moda_agent::tool::{
    CreateSubagentTool, GetSubagentTool, ListSubagentsTool, SendMessageTool, TerminateSubagentTool,
    Tool,
};
use oh_my_moda_config::settings::Settings;
use oh_my_moda_model::moda::ModaModel;
use serde_json::json;
use std::sync::Arc;

fn test_agent() -> Agent {
    let settings = Settings::default();
    let model = Arc::new(ModaModel::new("mock_endpoint".to_string(), None));
    Agent::new(model, Arc::new(settings))
}

// ---------- FR-001 / AC-001: --agent ----------

#[test]
fn test_agent_flag_known_type_is_kept() {
    let mut agent = test_agent();
    agent.set_default_agent_type(Some("code-review".to_string()));
    assert_eq!(agent.default_agent_type(), Some("code-review"));
}

#[test]
fn test_agent_flag_unknown_type_falls_back_to_default() {
    let mut agent = test_agent();
    agent.set_default_agent_type(Some("no-such-agent-type".to_string()));
    assert_eq!(agent.default_agent_type(), Some("default"));
}

#[test]
fn test_agent_flag_unset_stays_unset() {
    let agent = test_agent();
    assert_eq!(agent.default_agent_type(), None);
}

// ---------- FR-002 / AC-002: --agents ----------

#[test]
fn test_agents_json_single_object() {
    let agent = test_agent();
    let json = r#"{"name":"my-reviewer","description":"Reviews code","prompt":"You review code."}"#;
    agent.subagent_manager.load_agent_types_from_json(json, false).unwrap();
    let t = agent.subagent_manager.get_agent_type("my-reviewer");
    assert!(t.is_some());
    assert_eq!(t.unwrap().description, "Reviews code");
}

#[test]
fn test_agents_json_array() {
    let agent = test_agent();
    let json = r#"[
        {"name":"agent-a","description":"A","prompt":"prompt A"},
        {"name":"agent-b","description":"B","prompt":"prompt B","tools":["read"],"default_isolation":"worktree"}
    ]"#;
    agent.subagent_manager.load_agent_types_from_json(json, false).unwrap();
    let a = agent.subagent_manager.get_agent_type("agent-a").unwrap();
    assert_eq!(a.tools, Vec::<String>::new());
    let b = agent.subagent_manager.get_agent_type("agent-b").unwrap();
    assert_eq!(b.tools, vec!["read".to_string()]);
    assert_eq!(b.default_isolation, Some(IsolationMode::Worktree));
}

#[test]
fn test_agents_json_from_file() {
    let agent = test_agent();
    let path = std::env::temp_dir().join(format!("agents-test-{}.json", uuid::Uuid::new_v4()));
    std::fs::write(&path, r#"{"name":"file-agent","description":"From file","prompt":"prompt"}"#).unwrap();
    let result = agent.subagent_manager.load_agent_types_from_json(path.to_str().unwrap(), true);
    std::fs::remove_file(&path).ok();
    result.unwrap();
    assert!(agent.subagent_manager.get_agent_type("file-agent").is_some());
}

#[test]
fn test_agents_json_invalid_json_errors() {
    let agent = test_agent();
    let err = agent.subagent_manager.load_agent_types_from_json("{not json", false);
    assert!(err.is_err());
}

#[test]
fn test_agents_json_invalid_shape_errors() {
    let agent = test_agent();
    let err = agent.subagent_manager.load_agent_types_from_json("42", false);
    assert!(err.is_err());
    let err = agent.subagent_manager.load_agent_types_from_json(r#"[{"description":"no name"}]"#, false);
    assert!(err.is_err());
}

#[test]
fn test_agents_custom_type_overrides_builtin() {
    let agent = test_agent();
    let json = r#"{"name":"default","description":"Overridden default","prompt":"override prompt"}"#;
    agent.subagent_manager.load_agent_types_from_json(json, false).unwrap();
    assert_eq!(
        agent.subagent_manager.get_agent_type("default").unwrap().description,
        "Overridden default"
    );
}

#[test]
fn test_agents_loaded_type_is_usable_via_agent_flag() {
    let mut agent = test_agent();
    let json = r#"{"name":"custom-plumber","description":"d","prompt":"p"}"#;
    agent.subagent_manager.load_agent_types_from_json(json, false).unwrap();
    agent.set_default_agent_type(Some("custom-plumber".to_string()));
    assert_eq!(agent.default_agent_type(), Some("custom-plumber"));
}

// ---------- FR-003 / AC-003: background subagent creation ----------

#[test]
fn test_create_subagent_assigns_unique_uuids() {
    let agent = test_agent();
    let id1 = agent.subagent_manager.create_subagent("default", None).unwrap();
    let id2 = agent.subagent_manager.create_subagent("default", None).unwrap();
    assert_ne!(id1, id2);
}

#[test]
fn test_create_subagent_respects_isolation_modes() {
    let agent = test_agent();
    let none = agent.subagent_manager.create_subagent("default", Some(IsolationMode::None)).unwrap();
    let worktree = agent.subagent_manager.create_subagent("default", Some(IsolationMode::Worktree)).unwrap();
    let remote = agent.subagent_manager.create_subagent("default", Some(IsolationMode::Remote)).unwrap();
    assert_eq!(agent.subagent_manager.get_subagent(&none).unwrap().isolation, IsolationMode::None);
    assert_eq!(agent.subagent_manager.get_subagent(&worktree).unwrap().isolation, IsolationMode::Worktree);
    assert_eq!(agent.subagent_manager.get_subagent(&remote).unwrap().isolation, IsolationMode::Remote);
}

#[test]
fn test_create_subagent_uses_type_default_isolation() {
    let agent = test_agent();
    let json = r#"{"name":"isolated-agent","description":"d","prompt":"p","default_isolation":"worktree"}"#;
    agent.subagent_manager.load_agent_types_from_json(json, false).unwrap();
    let id = agent.subagent_manager.create_subagent("isolated-agent", None).unwrap();
    assert_eq!(agent.subagent_manager.get_subagent(&id).unwrap().isolation, IsolationMode::Worktree);
}

#[test]
fn test_create_subagent_unknown_type_errors() {
    let agent = test_agent();
    assert!(agent.subagent_manager.create_subagent("no-such-type", None).is_err());
}

#[tokio::test]
async fn test_create_subagent_tool_returns_uuid() {
    let agent = test_agent();
    let manager = Arc::new(agent.subagent_manager.clone());
    let tool = CreateSubagentTool::new(manager);
    let result = tool.invoke(json!({"agent_type": "default", "isolation": "none"})).await.unwrap();
    let id_str = result["subagent_id"].as_str().unwrap();
    uuid::Uuid::parse_str(id_str).unwrap();
}

// ---------- FR-004 / AC-004: message passing ----------

#[tokio::test]
async fn test_send_and_receive_messages() {
    let agent = test_agent();
    let id = agent.subagent_manager.create_subagent("default", None).unwrap();

    let send_tool = SendMessageTool::new(Arc::new(agent.subagent_manager.clone()));
    send_tool.invoke(json!({"subagent_id": id.to_string(), "message": "hello subagent"})).await.unwrap();

    let get_tool = GetSubagentTool::new(Arc::new(agent.subagent_manager.clone()));
    let result = get_tool.invoke(json!({"subagent_id": id.to_string()})).await.unwrap();
    let messages = result["messages"].as_array().unwrap();
    assert_eq!(messages.len(), 1);
    assert_eq!(messages[0], "hello subagent");
}

#[test]
fn test_send_message_to_unknown_subagent_errors() {
    let agent = test_agent();
    let bogus = uuid::Uuid::new_v4();
    assert!(agent.subagent_manager.send_message(&bogus, "hi").is_err());
}

// ---------- FR-005 / AC-003 / AC-005: lifecycle ----------

#[tokio::test]
async fn test_list_subagents_only_active() {
    let agent = test_agent();
    let manager = Arc::new(agent.subagent_manager.clone());
    let id1 = agent.subagent_manager.create_subagent("default", None).unwrap();
    let _id2 = agent.subagent_manager.create_subagent("default", None).unwrap();

    let list_tool = ListSubagentsTool::new(manager);
    let result = list_tool.invoke(json!({})).await.unwrap();
    assert_eq!(result["subagents"].as_array().unwrap().len(), 2);

    agent.subagent_manager.terminate_subagent(&id1).unwrap();
    let result = list_tool.invoke(json!({})).await.unwrap();
    let remaining = result["subagents"].as_array().unwrap();
    assert_eq!(remaining.len(), 1);
    assert_ne!(remaining[0]["id"].as_str().unwrap(), id1.to_string());
}

#[tokio::test]
async fn test_terminate_subagent_marks_terminated() {
    let agent = test_agent();
    let manager = Arc::new(agent.subagent_manager.clone());
    let id = agent.subagent_manager.create_subagent("default", None).unwrap();

    let term_tool = TerminateSubagentTool::new(manager);
    let result = term_tool.invoke(json!({"subagent_id": id.to_string()})).await.unwrap();
    assert_eq!(result["success"], true);

    assert_eq!(
        agent.subagent_manager.get_subagent(&id).unwrap().status,
        SubAgentStatus::Terminated
    );
}

#[tokio::test]
async fn test_terminate_unknown_subagent_errors() {
    let agent = test_agent();
    let manager = Arc::new(agent.subagent_manager.clone());
    let term_tool = TerminateSubagentTool::new(manager);
    let bogus = uuid::Uuid::new_v4().to_string();
    let result = term_tool.invoke(json!({"subagent_id": bogus})).await;
    assert!(result.is_err());
}

// ---------- FR-005 / AC-005: tools are registered on Agent ----------

#[test]
fn test_agent_registers_subagent_tools() {
    let agent = test_agent();
    for tool_name in ["create_subagent", "list_subagents", "get_subagent", "terminate_subagent"] {
        assert!(agent.tools.contains_key(tool_name), "missing tool: {}", tool_name);
    }
}

// ---------- SA-006 redo: message delivery pipeline (AC-004) ----------

#[test]
fn test_drain_messages_preserves_order_and_count() {
    let agent = test_agent();
    let id = agent.subagent_manager.create_subagent("default", None).unwrap();

    for msg in ["m1", "m2", "m3", "m4", "m5"] {
        agent.subagent_manager.send_message(&id, msg).unwrap();
    }

    let drained = agent.subagent_manager.drain_and_process_messages(&id).unwrap();
    assert_eq!(drained, 5);
    assert_eq!(
        agent.subagent_manager.get_processed_messages(&id),
        vec!["m1", "m2", "m3", "m4", "m5"]
    );
    // Second drain is a no-op.
    assert_eq!(agent.subagent_manager.drain_and_process_messages(&id).unwrap(), 0);
    assert_eq!(agent.subagent_manager.get_processed_messages(&id).len(), 5);
}

#[test]
fn test_drain_messages_status_returns_to_idle() {
    let agent = test_agent();
    let id = agent.subagent_manager.create_subagent("default", None).unwrap();
    assert_eq!(agent.subagent_manager.get_subagent(&id).unwrap().status, SubAgentStatus::Idle);

    agent.subagent_manager.send_message(&id, "hello").unwrap();
    agent.subagent_manager.drain_and_process_messages(&id).unwrap();
    assert_eq!(agent.subagent_manager.get_subagent(&id).unwrap().status, SubAgentStatus::Idle);
}

#[test]
fn test_drain_messages_on_terminated_agent_keeps_terminated_status() {
    let agent = test_agent();
    let id = agent.subagent_manager.create_subagent("default", None).unwrap();
    agent.subagent_manager.send_message(&id, "before terminate").unwrap();
    agent.subagent_manager.terminate_subagent(&id).unwrap();
    agent.subagent_manager.drain_and_process_messages(&id).unwrap();
    assert_eq!(
        agent.subagent_manager.get_subagent(&id).unwrap().status,
        SubAgentStatus::Terminated
    );
    assert_eq!(agent.subagent_manager.get_processed_messages(&id), vec!["before terminate"]);
}

#[tokio::test]
async fn test_get_subagent_tool_drains_and_reports_processed() {
    let agent = test_agent();
    let id = agent.subagent_manager.create_subagent("default", None).unwrap();
    agent.subagent_manager.send_message(&id, "alpha").unwrap();
    agent.subagent_manager.send_message(&id, "beta").unwrap();

    let get_tool = GetSubagentTool::new(Arc::new(agent.subagent_manager.clone()));
    let result = get_tool.invoke(json!({"subagent_id": id.to_string()})).await.unwrap();
    assert_eq!(result["status"], "idle");
    assert_eq!(result["processed_messages"], json!(["alpha", "beta"]));
    assert_eq!(result["messages"], json!(["alpha", "beta"]));
}

#[test]
fn test_list_subagents_drains_pending_messages() {
    let agent = test_agent();
    let id = agent.subagent_manager.create_subagent("default", None).unwrap();
    agent.subagent_manager.send_message(&id, "queued").unwrap();
    let listed = agent.subagent_manager.list_subagents();
    let entry = listed.iter().find(|s| s.id == id).expect("subagent should be listed");
    assert_eq!(entry.status, SubAgentStatus::Idle);
    assert_eq!(agent.subagent_manager.get_processed_messages(&id), vec!["queued"]);
}

#[test]
fn test_drain_with_no_messages_keeps_status() {
    let agent = test_agent();
    let id = agent.subagent_manager.create_subagent("default", None).unwrap();
    assert_eq!(agent.subagent_manager.drain_and_process_messages(&id).unwrap(), 0);
    assert_eq!(agent.subagent_manager.get_subagent(&id).unwrap().status, SubAgentStatus::Idle);
}

// ---------- SA-006 redo: interactive-path custom agent type resolution (AC-001) ----------

#[test]
fn test_interactive_style_load_then_set_default_agent_type() {
    // Mirrors interactive_loop: load --agents first, then validate --agent.
    let mut agent = test_agent();
    let json = r#"{"name":"acceptbot","description":"acceptance fixture bot","prompt":"You are terse."}"#;
    agent.subagent_manager.load_agent_types_from_json(json, false).unwrap();
    agent.set_default_agent_type(Some("acceptbot".to_string()));
    assert_eq!(agent.default_agent_type(), Some("acceptbot"));
}
