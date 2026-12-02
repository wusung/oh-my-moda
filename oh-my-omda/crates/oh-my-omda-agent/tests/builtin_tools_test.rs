use oh_my_omda_agent::agent::Agent;
use oh_my_omda_agent::tool::{BashTool, FsTool, ReadTool, WriteTool, EditTool, GlobTool, GrepTool, WebFetchTool};
use oh_my_omda_model::traits::{Model, Generation, GenerationChunk};
use std::sync::Arc;
use async_trait::async_trait;
use oh_my_omda_config::settings::Settings;
use serde_json::Value;
use futures::Stream;
use std::pin::Pin;

// Mock model for testing
struct MockModel;

#[async_trait::async_trait]
impl Model for MockModel {
    async fn generate(&self, _prompt: &str, _tools: Option<Vec<Value>>) -> Result<Generation, anyhow::Error> {
        // Return a simple response that doesn't invoke any tools
        Ok(Generation {
            text: "Test response".to_string(),
            tool_calls: Vec::new(),
        })
    }

    async fn stream(&self, _prompt: &str, _tools: Option<Vec<Value>>) -> Result<
        Pin<Box<dyn Stream<Item = Result<GenerationChunk, anyhow::Error>> + Send>>,
        anyhow::Error,
    > {
        // Return an empty stream for testing
        Ok(Box::pin(futures::stream::empty()))
    }
}

#[tokio::test]
async fn test_tool_registration() {
    // Create a mock model
    let model = Arc::new(MockModel);

    // Create agent and register all builtin tools
    let mut agent = Agent::new(model, Arc::new(Settings::default()));
    agent.register_tool(ReadTool::new());
    agent.register_tool(WriteTool::new());
    agent.register_tool(EditTool::new());
    agent.register_tool(BashTool::new());
    agent.register_tool(GlobTool::new());
    agent.register_tool(GrepTool::new());
    agent.register_tool(WebFetchTool::new());

    // Verify that all tools are registered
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

    // Create a temporary directory for testing
    let temp_dir = tempdir().unwrap();
    let test_file_path = temp_dir.path().join("test.txt");
    let test_file_str = test_file_path.to_str().unwrap();

    // Create a mock model
    let model = Arc::new(MockModel);

    // Create agent and register read/write tools
    let mut agent = Agent::new(model, Arc::new(Settings::default()));
    agent.register_tool(ReadTool::new());
    agent.register_tool(WriteTool::new());

    // Test writing a file
    let write_args = serde_json::json!({
        "path": test_file_str,
        "content": "Hello, World!"
    });

    let write_result = agent.tools.get("write").unwrap().invoke(write_args).await;
    assert!(write_result.is_ok(), "Write tool failed: {:?}", write_result.err());

    // Test reading the file
    let read_args = serde_json::json!({
        "path": test_file_str
    });

    let read_result = agent.tools.get("read").unwrap().invoke(read_args).await;
    assert!(read_result.is_ok(), "Read tool failed: {:?}", read_result.err());

    let read_value = read_result.unwrap();
    let content = read_value.get("content").unwrap().as_str().unwrap();
    assert_eq!(content, "Hello, World!", "File content mismatch");

    println!("Read and write tools working correctly!");
}

#[tokio::test]
async fn test_edit_tool() {
    use tempfile::tempdir;

    // Create a temporary directory for testing
    let temp_dir = tempdir().unwrap();
    let test_file_path = temp_dir.path().join("test.txt");
    let test_file_str = test_file_path.to_str().unwrap();

    // Create a test file with initial content
    std::fs::write(&test_file_path, "Hello, World!").unwrap();

    // Create a mock model
    let model = Arc::new(MockModel);

    // Create agent and register edit tool
    let mut agent = Agent::new(model, Arc::new(Settings::default()));
    agent.register_tool(EditTool::new());

    // Test editing the file
    let edit_args = serde_json::json!({
        "path": test_file_str,
        "old_string": "World",
        "new_string": "Rust"
    });

    let edit_result = agent.tools.get("edit").unwrap().invoke(edit_args).await;
    assert!(edit_result.is_ok(), "Edit tool failed: {:?}", edit_result.err());

    // Verify the file was modified
    let content = std::fs::read_to_string(test_file_path).unwrap();
    assert_eq!(content, "Hello, Rust!", "File was not edited correctly");

    println!("Edit tool working correctly!");
}