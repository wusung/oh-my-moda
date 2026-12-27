// Merged test file for builtin tools
use oh_my_moda_agent::agent::Agent;
use oh_my_moda_agent::tool::{BashTool, ReadTool, WriteTool, EditTool, GlobTool, GrepTool, WebFetchTool, Tool, validate_args};
use oh_my_moda_model::traits::{Model, Generation, GenerationChunk};
use std::sync::Arc;
use async_trait::async_trait;
use oh_my_moda_config::settings::Settings;
use serde_json::{Value, json};
use futures::Stream;
use std::pin::Pin;
use std::any::Any;
use crate::tool;

// Mock model for testing
struct MockModel;

#[async_trait::async_trait]
impl Model for MockModel {
    async fn generate(&self, _prompt: &str, _tools: Option<Vec<Value>>) -> Result<Generation, anyhow::Error> {
        Ok(Generation {
        thinking: Vec::new(), usage: None, text: "Test response".to_string(), tool_calls: Vec::new() })
    }
    async fn stream(&self, _prompt: &str, _tools: Option<Vec<Value>>) -> Result<Pin<Box<dyn Stream<Item = Result<GenerationChunk, anyhow::Error>> + Send>>, anyhow::Error> {
        Ok(Box::pin(futures::stream::empty()))
    }
}

struct DummyTool;

#[async_trait::async_trait]
impl Tool for DummyTool {
    fn name(&self) -> String {  "dummy".to_string() }
    fn description(&self) -> String {  "A dummy tool for testing".to_string() }
    fn input_schema(&self) -> serde_json::Value { json!({ "type": "object", "properties": { "file_path": {"type": "string"} }, "additionalProperties": false }) }
    async fn invoke(&self, _args: serde_json::Value) -> Result<serde_json::Value, anyhow::Error> { Ok(json!({})) }
    fn as_any(&self) -> &(dyn Any + 'static) { self }
}

#[test]
fn test_validate_args_rejects_additional_properties() {
    let schema = json!({ "type": "object", "properties": { "file_path": {"type": "string"} }, "additionalProperties": false });
    let args = json!({ "file_path": "/tmp/test", "extra_field": "should_fail" });
    assert!(validate_args(&args, &schema).is_err());
}

#[test]
fn test_validate_args_allows_valid_properties() {
    let schema = json!({ "type": "object", "properties": { "file_path": {"type": "string"} }, "additionalProperties": false });
    let args = json!({ "file_path": "/tmp/test" });
    assert!(validate_args(&args, &schema).is_ok());
}

#[test]
fn test_validate_args_ignores_additional_properties_when_true() {
    let schema = json!({ "type": "object", "properties": { "file_path": {"type": "string"} }, "additionalProperties": true });
    let args = json!({ "file_path": "/tmp/test", "extra_field": "should_pass" });
    assert!(validate_args(&args, &schema).is_ok());
}

#[tokio::test]
async fn test_tool_registration() {
    let model = Arc::new(MockModel);
    let mut agent = Agent::new(model, Arc::new(Settings::default()));
    agent.register_tool(ReadTool::new());
    agent.register_tool(WriteTool::new());
    agent.register_tool(EditTool::new());
    agent.register_tool(BashTool::new());
    agent.register_tool(GlobTool::new());
    agent.register_tool(GrepTool::new());
    agent.register_tool(WebFetchTool::new());
    assert!(agent.tools.contains_key("read"));
    assert!(agent.tools.contains_key("write"));
    assert!(agent.tools.contains_key("edit"));
    assert!(agent.tools.contains_key("bash"));
    assert!(agent.tools.contains_key("glob"));
    assert!(agent.tools.contains_key("grep"));
    assert!(agent.tools.contains_key("webfetch"));
    println!("All builtin tools successfully registered!");
}

#[tokio::test]
async fn test_read_write_tools() {
    use tempfile::tempdir;
    let temp_dir = tempdir().unwrap();
    let test_file_path = temp_dir.path().join("test.txt");
    let test_file_str = test_file_path.to_str().unwrap();
    let model = Arc::new(MockModel);
    let mut agent = Agent::new(model, Arc::new(Settings::default()));
    agent.register_tool(ReadTool::new());
    agent.register_tool(WriteTool::new());
    let write_args = serde_json::json!({ "path": test_file_str, "content": "Hello, World!" });
    let write_result = agent.tools.get("write").unwrap().invoke(write_args).await;
    assert!(write_result.is_ok(), "Write tool failed: {:?}", write_result.err());
    let read_args = serde_json::json!({ "path": test_file_str });
    let read_result = agent.tools.get("read").unwrap().invoke(read_args).await;
    assert!(read_result.is_ok(), "Read tool failed: {:?}", read_result.err());
    let read_value = read_result.unwrap();
    let content = read_value.get("content").unwrap().as_str().unwrap();
    assert_eq!(content, "1\tHello, World!", "File content mismatch"); // SA-313：每行帶行號
    println!("Read and write tools working correctly!");
}

#[tokio::test]
async fn test_edit_tool() {
    use tempfile::tempdir;
    let temp_dir = tempdir().unwrap();
    let test_file_path = temp_dir.path().join("test.txt");
    let test_file_str = test_file_path.to_str().unwrap();
    std::fs::write(&test_file_path, "Hello, World!").unwrap();
    let model = Arc::new(MockModel);
    let mut agent = Agent::new(model, Arc::new(Settings::default()));
    agent.register_tool(EditTool::new());
    let edit_args = serde_json::json!({ "path": test_file_str, "old_string": "World", "new_string": "Rust" });
    let edit_result = agent.tools.get("edit").unwrap().invoke(edit_args).await;
    assert!(edit_result.is_ok(), "Edit tool failed: {:?}", edit_result.err());
    let content = std::fs::read_to_string(test_file_path).unwrap();
    assert_eq!(content, "Hello, Rust!", "File was not edited correctly");
    println!("Edit tool working correctly!");
}
