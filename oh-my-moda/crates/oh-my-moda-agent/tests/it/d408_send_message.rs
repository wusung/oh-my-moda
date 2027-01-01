//! D-408：送給子代理的訊息不會被讀取（佇列只在子代理啟動時取一次），兩個入口都要如實回報。

use oh_my_moda_agent::agent::Agent;
use oh_my_moda_agent::tool::{SendMessageTool, Tool};
use oh_my_moda_config::settings::Settings;
use oh_my_moda_model::moda::ModaModel;
use serde_json::{json, Value};
use std::sync::Arc;
use uuid::Uuid;

const UNSUPPORTED: &str = "message delivery to a running or finished subagent is not supported yet";

fn test_agent() -> Agent {
    let model = Arc::new(ModaModel::new("mock_endpoint".to_string(), None));
    Agent::new(model, Arc::new(Settings::default()))
}

#[tokio::test]
async fn d408_the_tool_reports_that_nothing_is_delivered() {
    let agent = test_agent();
    let id = agent.subagent_manager.create_subagent("default", None).unwrap();
    let tool = SendMessageTool::new(agent.subagent_manager.clone());
    let send = |id: Uuid| tool.invoke(json!({"subagent_id": id.to_string(), "message": "hello"}));

    let error = send(id).await.unwrap_err().to_string();
    assert_eq!(error, UNSUPPORTED);
    assert!(agent.subagent_manager.drain_messages(&id).is_empty());
    assert!(agent.subagent_manager.get_messages(&id).is_empty());

    let error = send(Uuid::new_v4()).await.unwrap_err().to_string();
    assert!(error.starts_with("Subagent not found"), "{error}");
}

#[test]
fn d408_the_schema_names_both_arguments() {
    let agent = test_agent();
    let schema: Value = SendMessageTool::new(agent.subagent_manager.clone()).input_schema();
    assert_eq!(schema["required"], json!(["subagent_id", "message"]));
    for name in ["subagent_id", "message"] {
        assert_eq!(schema["properties"][name]["type"], "string", "{schema}");
    }
}

#[tokio::test]
async fn d408_the_slash_command_does_not_claim_success() {
    let mut agent = test_agent();
    let id = agent.subagent_manager.create_subagent("default", None).unwrap();
    for (target, expected) in [(id, UNSUPPORTED), (Uuid::new_v4(), "Subagent not found")] {
        let shown = agent.handle_slash_command(&format!("/agent send {target} hello")).await.unwrap().unwrap();
        assert!(shown.contains(expected) && !shown.contains("Message sent"), "{shown}");
    }
    assert!(agent.subagent_manager.get_messages(&id).is_empty());
}
