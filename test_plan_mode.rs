use oh_my_moda_agent::tool::{EnterPlanMode, ExitPlanMode, Tool};
use oh_my_moda_config::settings::Settings;
use serde_json::{json, Value};
use std::sync::Arc;
use tokio;

#[tokio::test]
async fn test_enter_plan_mode_tool() {
    let tool = EnterPlanMode::new();

    // Test that the tool has the correct name
    assert_eq!(tool.name(), "EnterPlanMode");

    // Test that the tool has the correct description
    assert_eq!(tool.description(), "Enter plan mode: allows model to explore and create plans without making changes");

    // Test that the input schema is correct (no parameters)
    let schema = tool.input_schema();
    assert_eq!(schema["type"], "object");
    assert_eq!(schema["properties"].as_object().unwrap().len(), 0);
    assert_eq!(schema["additionalProperties"], json!(false));

    // Test invoking the tool
    let result = tool.invoke(json!({})).await.unwrap();
    assert_eq!(result["status"], "info");
    assert!(result["message"].as_str().unwrap().contains("Use /plan slash command"));
}

#[tokio::test]
async fn test_exit_plan_mode_tool() {
    let settings = Arc::new(Settings::default());
    let tool = ExitPlanMode::new(settings);

    // Test that the tool has the correct name
    assert_eq!(tool.name(), "ExitPlanMode");

    // Test that the tool has the correct description
    assert_eq!(tool.description(), "Exit plan mode: submit your plan for approval. After approval, the session will switch to the selected permission mode.");

    // Test that the input schema is correct (requires plan parameter)
    let schema = tool.input_schema();
    assert_eq!(schema["type"], "object");
    let properties = schema["properties"].as_object().unwrap();
    assert_eq!(properties.len(), 1);
    assert!(properties.contains_key("plan"));
    let plan_prop = properties.get("plan").unwrap();
    assert_eq!(plan_prop["type"], "string");
    assert_eq!(plan_prop["description"].as_str().unwrap(), "The plan to submit for approval");
    let required = schema["required"].as_array().unwrap();
    assert_eq!(required.len(), 1);
    assert_eq!(required[0], "plan");
    assert_eq!(schema["additionalProperties"], json!(false));

    // Test invoking the tool with a plan
    let plan_content = "This is a test plan for implementing feature X.";
    let result = tool.invoke(json!({ "plan": plan_content })).await.unwrap();
    assert_eq!(result["status"], "plan_submitted");
    assert!(result["message"].as_str().unwrap().contains("Plan submitted for approval"));
    assert!(result["plan_file"].is_string());
    assert_eq!(result["plan_content"], json!(plan_content));
    assert!(result["approval_options"].is_array());
    let options = result["approval_options"].as_array().unwrap();
    assert_eq!(options.len(), 3);
    assert_eq!(options[0], "accept-auto");
    assert_eq!(options[1], "accept-manual");
    assert_eq!(options[2], "keep-planning");

    // Test invoking the tool without a plan (should fail)
    let err = tool.invoke(json!({})).await.unwrap_err();
    assert!(err.to_string().contains("Missing or invalid 'plan' argument"));
}