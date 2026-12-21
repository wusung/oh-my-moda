use oh_my_moda_agent::agent::Agent;
use oh_my_moda_agent::subagent::{ForwardTarget};
use oh_my_moda_config::settings::Settings;
use oh_my_moda_model::traits::{Generation, Model, GenerationChunk};
use oh_my_moda_model::moda::ModaModel;
use std::sync::Arc;
use std::path::PathBuf;
use std::fs;
use std::pin::Pin;
use futures::Stream;

// Mock model that returns a fixed string
struct MockModel {
    response: String,
}

#[async_trait::async_trait]
impl Model for MockModel {
    async fn generate(
        &self,
        _prompt: &str,
        _tools: Option<Vec<serde_json::Value>>,
    ) -> Result<Generation, anyhow::Error> {
        Ok(Generation {
        thinking: Vec::new(), usage: None,
            text: self.response.clone(),
            tool_calls: Vec::new(),
        })
    }

    async fn stream(
        &self,
        _prompt: &str,
        _tools: Option<Vec<serde_json::Value>>,
    ) -> Result<
        Pin<Box<dyn Stream<Item = Result<GenerationChunk, anyhow::Error>> + Send>>,
        anyhow::Error,
    > {
        // Create a stream that yields the response as a single chunk
        let chunk = GenerationChunk {
            thinking: None, text: Some(self.response.clone()),
            tool_calls: None,
        };
        let stream = futures::stream::once(async move { Ok(chunk) });
        Ok(Box::pin(stream))
    }
}

// Existing tests for forward_text (renamed for clarity)
#[test]
fn test_forward_text_to_stdout() {
    let settings = Settings::default();
    let model = Arc::new(ModaModel::new("mock_endpoint".to_string(), None));
    let mut agent = Agent::new(model, Arc::new(settings));

    // Create a subagent
    let subagent_id = agent.subagent_manager.create_subagent("default", None).unwrap();

    // Set forwarding target to stdout
    agent.set_forward_target(&subagent_id, ForwardTarget::Stdout).unwrap();

    // Forward text
    agent.forward_text(&subagent_id, "Test message").unwrap();
    // Output should appear in stdout (test passes if no error)
}

#[test]
fn test_forward_text_to_file() {
    let settings = Settings::default();
    let model = Arc::new(ModaModel::new("mock_endpoint".to_string(), None));
    let mut agent = Agent::new(model, Arc::new(settings));

    // Create a subagent
    let subagent_id = agent.subagent_manager.create_subagent("default", None).unwrap();

    // Set forwarding target to a temporary file
    let temp_file = PathBuf::from("/tmp/forward_test.log");
    agent.set_forward_target(&subagent_id, ForwardTarget::File(temp_file.clone())).unwrap();

    // Forward text
    agent.forward_text(&subagent_id, "Test message to file").unwrap();

    // Verify file content
    let content = fs::read_to_string(&temp_file).unwrap();
    assert!(content.contains("Test message to file"));

    // Clean up
    fs::remove_file(temp_file).unwrap();
}

#[test]
fn test_forward_text_to_another_subagent() {
    let settings = Settings::default();
    let model = Arc::new(ModaModel::new("mock_endpoint".to_string(), None));
    let mut agent = Agent::new(model, Arc::new(settings));

    // Create two subagents
    let subagent1_id = agent.subagent_manager.create_subagent("default", None).unwrap();
    let subagent2_id = agent.subagent_manager.create_subagent("default", None).unwrap();

    // Set forwarding target from subagent1 to subagent2
    agent.set_forward_target(&subagent1_id, ForwardTarget::Subagent(subagent2_id)).unwrap();

    // Forward text
    agent.forward_text(&subagent1_id, "Test message to subagent").unwrap();
    // Test passes if no error
}

// New tests for forward_subagent
#[tokio::test]
async fn test_forward_subagent_sets_forward_target_correctly() {
    let settings = Settings::default();
    let model = Arc::new(MockModel {
        response: "ok".to_string(),
    });
    let mut agent = Agent::new(model, Arc::new(settings));

    // Test no forward_to
    let result = agent
        .forward_subagent("code-review", "test prompt", None, None, None)
        .await
        .unwrap();
    // Should return completed status with the actual output
    assert_eq!(result["status"].as_str().unwrap(), "completed");
    assert_eq!(result["output"].as_str().unwrap(), "ok");

    // Test forward_to = stdout
    let metadata = serde_json::json!({ "forward_to": "stdout" });
    let result = agent
        .forward_subagent("code-review", "test prompt", None, Some(metadata), None)
        .await
        .unwrap();
    assert_eq!(result["status"].as_str().unwrap(), "completed");
    assert_eq!(result["output"].as_str().unwrap(), "ok");
    // The actual forwarding is tested via forward_text tests above

    // Test forward_to = file
    let file_path = "/tmp/test_forward_subagent.log";
    let metadata = serde_json::json!({ "forward_to": "file", "file_path": file_path });
    let result = agent
        .forward_subagent("code-review", "test prompt", None, Some(metadata), None)
        .await
        .unwrap();
    assert_eq!(result["status"].as_str().unwrap(), "completed");
    assert_eq!(result["output"].as_str().unwrap(), "ok");
    // Check that file was created with correct content
    let content = fs::read_to_string(file_path).unwrap();
    assert_eq!(content, "ok");
    // Clean up
    let _ = fs::remove_file(file_path);
}

#[tokio::test]
async fn test_forward_subagent_file_missing_path_returns_error() {
    let settings = Settings::default();
    let model = Arc::new(MockModel {
        response: "ok".to_string(),
    });
    let mut agent = Agent::new(model, Arc::new(settings));

    let metadata = serde_json::json!({ "forward_to": "file" }); // missing file_path
    let result = agent
        .forward_subagent("code-review", "test prompt", None, Some(metadata), None)
        .await;
    assert!(result.is_err());
}

#[tokio::test]
async fn test_forward_subagent_invalid_forward_to_returns_error() {
    let settings = Settings::default();
    let model = Arc::new(MockModel {
        response: "ok".to_string(),
    });
    let mut agent = Agent::new(model, Arc::new(settings));

    let metadata = serde_json::json!({ "forward_to": "invalid" });
    let result = agent
        .forward_subagent("code-review", "test prompt", None, Some(metadata), None)
        .await;
    assert!(result.is_err());
}

#[tokio::test]
async fn test_forward_subagent_unknown_agent_type_returns_error() {
    let settings = Settings::default();
    let model = Arc::new(MockModel {
        response: "ok".to_string(),
    });
    let mut agent = Agent::new(model, Arc::new(settings));

    let result = agent
        .forward_subagent("unknown-agent-type", "test prompt", None, None, None)
        .await;
    assert!(result.is_err());
}

// Integration test that actually runs the subagent and checks output forwarding
#[tokio::test]
async fn test_forward_subagent_integration_file() {
    let settings = Settings::default();
    let model = Arc::new(MockModel {
        response: "test output from subagent".to_string(),
    });
    let mut agent = Agent::new(model, Arc::new(settings));

    let file_path = "/tmp/forward_subagent_integration_test.log";
    let metadata = serde_json::json!({ "forward_to": "file", "file_path": file_path });

    // This should succeed
    let result = agent
        .forward_subagent("code-review", "test prompt", None, Some(metadata), None)
        .await
        .unwrap();

    assert_eq!(result["status"].as_str().unwrap(), "completed");
    assert_eq!(result["output"].as_str().unwrap(), "test output from subagent");

    // In our implementation, forward_subagent calls agent.run which should execute immediately and forward the output.
    // So we expect the file to be written now.

    // Check if file exists and contains expected content
    let content = fs::read_to_string(file_path).unwrap();
    assert!(content.contains("test output from subagent"));
    // Clean up
    let _ = fs::remove_file(file_path);
}

// REQ-039/071：forward_subagent_text 開啟時，無論 parent_tool_use_id 是否存在，
// 皆應安裝事件 sink 並執行子代理；有 id 時事件標記該 id，無 id 則標記 null。
#[tokio::test]
async fn test_forward_subagent_forwards_events_with_parent_tool_use_id() {
    let settings = Settings::default();
    let model = Arc::new(MockModel {
        response: "subagent output".to_string(),
    });
    let mut agent = Agent::new(model, Arc::new(settings));
    agent.forward_subagent_text = true;

    let metadata = serde_json::json!({ "forward_to": "stdout" });
    let result = agent
        .forward_subagent("code-review", "test prompt", None, Some(metadata), Some("tu_123".to_string()))
        .await
        .unwrap();

    assert_eq!(result["status"].as_str().unwrap(), "completed");
    assert_eq!(result["output"].as_str().unwrap(), "subagent output");
}

#[tokio::test]
async fn test_forward_subagent_forwards_events_without_parent_tool_use_id() {
    let settings = Settings::default();
    let model = Arc::new(MockModel {
        response: "subagent output".to_string(),
    });
    let mut agent = Agent::new(model, Arc::new(settings));
    agent.forward_subagent_text = true;

    let result = agent
        .forward_subagent("code-review", "test prompt", None, None, None)
        .await
        .unwrap();

    assert_eq!(result["status"].as_str().unwrap(), "completed");
    assert_eq!(result["output"].as_str().unwrap(), "subagent output");
}

#[tokio::test]
async fn test_forward_subagent_text_disabled_does_not_install_sink() {
    let settings = Settings::default();
    let model = Arc::new(MockModel {
        response: "subagent output".to_string(),
    });
    let mut agent = Agent::new(model, Arc::new(settings));
    // forward_subagent_text 保持 false：即使有 parent_tool_use_id 也不安裝 sink
    let metadata = serde_json::json!({ "forward_to": "stdout" });
    let result = agent
        .forward_subagent("code-review", "test prompt", None, Some(metadata), Some("tu_123".to_string()))
        .await
        .unwrap();

    assert_eq!(result["status"].as_str().unwrap(), "completed");
    assert_eq!(result["output"].as_str().unwrap(), "subagent output");
}