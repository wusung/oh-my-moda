use oh_my_moda_agent::AgenticLoop;
use oh_my_moda_agent::tool::{EnterPlanMode, ExitPlanMode, Tool};
use oh_my_moda_config::settings::{Settings, PermissionMode};
use oh_my_moda_model::traits::{Generation, ToolCall, Model, GenerationChunk};
use serde_json::{json, Value};
use std::sync::{Arc, atomic::{AtomicUsize, Ordering}};
use std::collections::HashMap;
use std::any::Any;
use std::pin::Pin;
use futures::Stream;
use tokio;
use async_trait::async_trait;
use crate::tool;

#[tokio::test]
async fn test_enter_plan_mode_tool() {
    let plan_mode = oh_my_moda_agent::plan_mode::PlanModeState::new(
        oh_my_moda_config::settings::PermissionMode::Manual,
    );
    let tool = EnterPlanMode::new(plan_mode.clone());

    // Test that the tool has the correct name
    assert_eq!(tool.name(), "EnterPlanMode");

    // Test that the tool has the correct description
    assert_eq!(tool.description(), "Enter plan mode: explore and create a plan without making changes. Use it only when the right approach is genuinely unclear. If the approach is clear, start the work. Do not use it for research or for reading code.");

    // Test that the input schema is correct (no parameters)
    let schema = tool.input_schema();
    assert_eq!(schema["type"], "object");
    assert_eq!(schema["properties"].as_object().unwrap().len(), 0);
    assert_eq!(schema["additionalProperties"], json!(false));

    // Test invoking the tool switches to plan mode (FR-203-02)
    let result = tool.invoke(json!({})).await.unwrap();
    assert_eq!(result["status"], "plan_mode_entered");
    assert_eq!(plan_mode.get(), oh_my_moda_config::settings::PermissionMode::Plan);

    // Idempotent: invoking again is a no-op (still plan mode)
    let result2 = tool.invoke(json!({})).await.unwrap();
    assert_eq!(result2["status"], "plan_mode_entered");
    assert_eq!(plan_mode.get(), oh_my_moda_config::settings::PermissionMode::Plan);
}

#[tokio::test]
async fn test_exit_plan_mode_tool() {
    let mut settings = Settings::default();
    settings.permissions.plans_directory = "~/.moda/plans".to_string();
    let settings = Arc::new(settings);
    let plan_mode = oh_my_moda_agent::plan_mode::PlanModeState::new(
        oh_my_moda_config::settings::PermissionMode::Plan,
    );
    let seq = oh_my_moda_agent::plan_mode::PlanSeq::default();
    let tool = ExitPlanMode::new(
        settings.clone(),
        plan_mode.clone(),
        "test-session-001".to_string(),
        seq.clone(),
    );

    // Test that the tool has the correct name
    assert_eq!(tool.name(), "ExitPlanMode");

    // Test that the tool has the correct description
    assert_eq!(tool.description(), "Exit plan mode: submit your plan for approval. After approval, the session will switch to the selected permission mode. Submitting the plan already asks the user for approval; do not ask separately.");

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

    // Test invoking the tool with a plan (non-TTY: skips approval UI, keeps planning)
    let plan_content = "This is a test plan for implementing feature X.";
    let result = tool.invoke(json!({ "plan": plan_content })).await.unwrap();
    assert_eq!(result["status"], "keep_planning");
    assert!(result["plan_file"].is_string());
    assert_eq!(result["plan_content"], json!(plan_content));
    assert_eq!(result["permission_mode"], "plan");
    // Plan file should exist on disk
    let plan_file = result["plan_file"].as_str().unwrap();
    assert!(std::path::Path::new(plan_file).exists());
    let content = std::fs::read_to_string(plan_file).unwrap();
    assert_eq!(content, plan_content);
    // Clean up
    let _ = std::fs::remove_file(plan_file);

    // Test invoking the tool without a plan (should fail)
    let err = tool.invoke(json!({})).await.unwrap_err();
    assert!(err.to_string().contains("Missing or invalid 'plan' argument"));
}

#[tokio::test]
async fn test_plan_mode_readonly_and_nonreadonly() {
    // Set up settings with plan mode
    let mut settings = Settings::default();
    settings.permissions.mode = PermissionMode::Plan;
    let settings = Arc::new(settings);

    // We'll create a counting tool for Bash to see if it executes
    let bash_calls = Arc::new(AtomicUsize::new(0));
    let mut tools = HashMap::new();
    tools.insert(
        "bash".to_string(),
        Arc::new(CountingTool { calls: bash_calls.clone() }) as Arc<dyn Tool>,
    );
    // Also create a counting tool for Read to see if it executes
    let read_calls = Arc::new(AtomicUsize::new(0));
    tools.insert(
        "read".to_string(),
        Arc::new(CountingReadTool { calls: read_calls.clone() }) as Arc<dyn Tool>,
    );

    // Mock model: first returns a Bash tool call, then a Read tool call, then final answer
    let mock_model = MockModel {
        responses: vec![
            Generation {
                thinking: Vec::new(), usage: None,
                text: "I'll use the bash tool to create a file, then read a file.".to_string(),
                tool_calls: vec![
                    ToolCall {
                        id: "call_1".to_string(),
                        name: "bash".to_string(),
                        args: json!({ "command": "touch x" }),
                    },
                    ToolCall {
                        id: "call_2".to_string(),
                        name: "read".to_string(),
                        args: json!({ "path": "test.txt" }),
                    },
                ],
            },
            Generation {
                thinking: Vec::new(), usage: None,
                text: "I have completed the task.".to_string(),
                tool_calls: Vec::new(),
            },
        ],
        call_count: AtomicUsize::new(0),
    };

    let mut loop_ = AgenticLoop::new(Arc::new(mock_model), tools, settings);
    let result = loop_.run("test prompt".to_string(), None).await;

    // The loop should complete successfully
    assert!(result.is_ok());

    // In plan mode, the Bash tool should not execute (so call count remains 0)
    assert_eq!(bash_calls.load(Ordering::SeqCst), 0, "Bash tool should not execute in plan mode");

    // The Read tool should execute (so call count should be 1)
    assert_eq!(read_calls.load(Ordering::SeqCst), 1, "Read tool should execute in plan mode");
}

/// A mock tool that mimics the Bash tool for testing purposes.
struct CountingTool {
    calls: Arc<AtomicUsize>,
}

#[async_trait]
impl Tool for CountingTool {
    fn name(&self) -> String {  "bash".to_string() }
    fn description(&self) -> String {  "Bash tool for testing".to_string() }
    fn input_schema(&self) -> Value {
        json!({ "type": "object", "properties": { "command": { "type": "string" } }, "required": ["command"] })
    }
    async fn invoke(&self, _args: Value) -> Result<Value, anyhow::Error> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        // Simulate running a command by returning a dummy output
        Ok(json!({ "output": "dummy output" }))
    }
    fn as_any(&self) -> &dyn Any { self }
}

/// A mock tool that mimics the Read tool for testing purposes.
struct CountingReadTool {
    calls: Arc<AtomicUsize>,
}

#[async_trait]
impl Tool for CountingReadTool {
    fn name(&self) -> String {  "read".to_string() }
    fn description(&self) -> String {  "Read tool for testing".to_string() }
    fn input_schema(&self) -> Value {
        json!({ "type": "object", "properties": { "path": { "type": "string" } }, "required": ["path"] })
    }
    async fn invoke(&self, _args: Value) -> Result<Value, anyhow::Error> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        // Simulate reading a file by returning a dummy content
        Ok(json!({ "content": "dummy file content" }))
    }
    fn as_any(&self) -> &dyn Any { self }
}

/// A mock model that returns predefined responses.
struct MockModel {
    responses: Vec<Generation>,
    call_count: AtomicUsize,
}

#[async_trait]
impl Model for MockModel {
    async fn generate(
        &self,
        _prompt: &str,
        _tools: Option<Vec<Value>>,
    ) -> Result<Generation, anyhow::Error> {
        let index = self.call_count.fetch_add(1, Ordering::SeqCst);
        if let Some(response) = self.responses.get(index) {
            Ok(response.clone())
        } else {
            // Return a final generation with no tool calls if we run out of predefined responses
            Ok(Generation {
                thinking: Vec::new(), usage: None,
                text: "I have completed the task.".to_string(),
                tool_calls: Vec::new(),
            })
        }
    }

    async fn stream(
        &self,
        _prompt: &str,
        _tools: Option<Vec<Value>>,
    ) -> Result<
        Pin<Box<dyn Stream<Item = Result<GenerationChunk, anyhow::Error>> + Send>>,
        anyhow::Error,
    > {
        // For simplicity, we'll just convert our generate response to a stream
        let generation = self.generate(_prompt, _tools).await?;
        let stream = futures::stream::once(async move { Ok(GenerationChunk {
            thinking: None, text: Some(generation.text),
            tool_calls: Some(generation.tool_calls),
        }) });
        Ok(Box::pin(stream))
    }
}