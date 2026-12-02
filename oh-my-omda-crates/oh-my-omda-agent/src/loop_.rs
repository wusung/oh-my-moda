#[cfg(test)]
mod tests {
    use super::*;
    use oh_my_omda_model::traits::{Generation, Model, ToolCall};
    use serde_json::{json, Value};
    use async_trait::async_trait;
    use std::collections::HashMap;
    use std::sync::Arc;
    use futures::{Stream, StreamExt};
    use std::pin::Pin;
    use std::sync::Mutex;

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
            let idx = self.call_count.load(Ordering::Relaxed);
            if idx < self.responses.len() {
                let resp = self.responses[idx].clone();
                self.call_count.store(idx + 1, Ordering::Relaxed);
                Ok(resp)
            } else {
                // Default response if we run out of predefined responses
                Ok(Generation {
                    text: "I'm not sure how to help with that.".to_string(),
                    tool_calls: Vec::new(),
                })
            }
        }

        async fn stream(
            &self,
            _prompt: &str,
            _tools: Option<Vec<Value>>,
        ) -> Result<
            Pin<Box<dyn Stream<Item = Result<oh_my_omda_model::traits::GenerationChunk, anyhow::Error>> + Send>>,
            anyhow::Error,
        > {
            // For simplicity, we'll just convert our generate response to a stream
            let generation = self.generate(_prompt, _tools).await?;
            let stream = futures::stream::once(async move { Ok(oh_my_omda_model::traits::GenerationChunk {
                text: Some(generation.text),
                tool_calls: Some(generation.tool_calls),
            }) });
            Ok(Box::pin(stream))
        }
    }

    // Simple test tool that returns a fixed response
    struct TestTool;

    #[async_trait]
    impl Tool for TestTool {
        fn name(&self) -> &'static str {
            "test_tool"
        }

        fn description(&self) -> &'static str {
            "A test tool for verification"
        }

        fn input_schema(&self) -> Value {
            json!({
                "type": "object",
                "properties": {
                    "input": {
                        "type": "string",
                        "description": "Input to process"
                    }
                },
                "required": ["input"]
            })
        }

        async fn invoke(&self, args: Value) -> Result<Value, anyhow::Error> {
            let input = args.get("input")
                .and_then(|v| v.as_str())
                .unwrap_or("default");

            Ok(json!({
                "result": format!("Processed: {}", input),
                "tool": "test_tool"
            }))
        }
    }

    #[tokio::test]
    async fn test_tool_calling_flow() {
        // Create a mock model that will:
        // 1. First call: return a tool call to test_tool
        // 2. Second call: return a final answer after seeing the tool result
        let mock_model = MockModel {
            responses: vec![
                // First response: ask to use the test tool
                Generation {
                    text: "I'll use the test tool to process this input.".to_string(),
                    tool_calls: vec![ToolCall {
                        id: "call_1".to_string(),
                        name: "test_tool".to_string(),
                        args: json!({ "input": "hello world" }),
                    }],
                },
                // Second response: final answer after seeing tool result
                Generation {
                    text: "The test tool processed 'hello world' and returned: Processed: hello world".to_string(),
                    tool_calls: Vec::new(),
                }
            ],
            call_count: AtomicUsize::new(0),
        };

        // Create agentic loop with mock model and test tool
        let mut tools = HashMap::new();
        tools.insert("test_tool".to_string(), Arc::new(TestTool) as Arc<dyn Tool>);

        // Create default settings
        let settings = Arc::new(Settings::default());

        let mut loop_ = AgenticLoop::new(Arc::new(mock_model), tools.clone(), settings.clone());

        // Run the agentic loop
        let result = loop_.run("Please use the test tool to process 'hello world'.".to_string()).await;

        // Verify the result
        assert!(result.is_ok());
        let final_text = result.unwrap();

        // Check that the final answer incorporates the tool result
        assert!(final_text.contains("Processed: hello world"));
        assert!(final_text.contains("test tool"));
    }

    #[tokio::test]
    async fn test_permission_checking() {
        // Test with manual mode (should require permission)
        let mut tools = HashMap::new();
        let mut settings = Settings::default();
        settings.permissions.mode = PermissionMode::Manual;
        let settings = Arc::new(settings);
        let mock_model = MockModel {
            responses: vec![
                Generation {
                    text: "Test response".to_string(),
                    tool_calls: Vec::new(),
                }
            ],
            call_count: AtomicUsize::new(0),
        };
        let mut loop_ = AgenticLoop::new(Arc::new(mock_model), tools.clone(), settings.clone());

        // Test permission checking - manual mode should require permission for all tools
        assert!(loop_.check_permission("bash", &json!({})).unwrap());
        assert!(loop_.check_permission("write", &json!({})).unwrap());

        // Test with acceptEdits mode
        let mut tools = HashMap::new();
        let mut settings = Settings::default();
        settings.permissions.mode = PermissionMode::AcceptEdits;
        let settings = Arc::new(settings);
        let mock_model = MockModel {
            responses: vec![
                Generation {
                    text: "Test response".to_string(),
                    tool_calls: Vec::new(),
                }
            ],
            call_count: AtomicUsize::new(0),
        };
        let mut loop_ = AgenticLoop::new(Arc::new(mock_model), tools.clone(), settings.clone());

        // acceptEdits: should NOT require permission for file edits, SHOULD for others
        assert!(!loop_.check_permission("write", &json!({})).unwrap()); // File edit - no permission needed
        assert!(!loop_.check_permission("edit", &json!({})).unwrap()); // File edit - no permission needed
        assert!(loop_.check_permission("bash", &json!({})).unwrap()); // Not file edit - permission needed

        // Test with bypassPermissions mode
        let mut tools = HashMap::new();
        let mut settings = Settings::default();
        settings.permissions.mode = PermissionMode::BypassPermissions;
        let settings = Arc::new(settings);
        let mock_model = MockModel {
            responses: vec![
                Generation {
                    text: "Test response".to_string(),
                    tool_calls: Vec::new(),
                }
            ],
            call_count: AtomicUsize::new(0),
        };
        let mut loop_ = AgenticLoop::new(Arc::new(mock_model), tools.clone(), settings.clone());

        // bypassPermissions: should NOT require permission for anything
        assert!(!loop_.check_permission("bash", &json!({})).unwrap());
        assert!(!loop_.check_permission("write", &json!({})).unwrap());

        // Test with dontAsk mode
        let mut tools = HashMap::new();
        let mut settings = Settings::default();
        settings.permissions.mode = PermissionMode::DontAsk;
        let settings = Arc::new(settings);
        let mock_model = MockModel {
            responses: vec![
                Generation {
                    text: "Test response".to_string(),
                    tool_calls: Vec::new(),
                }
            ],
            call_count: AtomicUsize::new(0),
        };
        let mut loop_ = AgenticLoop::new(Arc::new(mock_model), tools.clone(), settings.clone());

        // dontAsk: should NOT require permission for anything
        assert!(!loop_.check_permission("bash", &json!({})).unwrap());
        assert!(!loop_.check_permission("write", &json!({})).unwrap());

        // Test with plan mode
        let mut tools = HashMap::new();
        let mut settings = Settings::default();
        settings.permissions.mode = PermissionMode::Plan;
        let settings = Arc::new(settings);
        let mock_model = MockModel {
            responses: vec![
                Generation {
                    text: "Test response".to_string(),
                    tool_calls: Vec::new(),
                }
            ],
            call_count: AtomicUsize::new(0),
        };
        let mut loop_ = AgenticLoop::new(Arc::new(mock_model), tools.clone(), settings.clone());

        // plan: should indicate we need to "ask" (but will deny execution)
        assert!(loop_.check_permission("bash", &json!({})).unwrap());
        assert!(loop_.check_permission("write", &json!({})).unwrap());
    }

    #[tokio::test]
    async fn test_tool_description() {
        let mut tools = HashMap::new();
        let settings = Arc::new(Settings::default());
        let mock_model = MockModel {
            responses: vec![Generation {
                text: "Test response".to_string(),
                tool_calls: Vec::new(),
            }],
            call_count: AtomicUsize::new(0),
        };
        let mut loop_ = AgenticLoop::new(Arc::new(mock_model), tools.clone(), settings.clone());

        // Test bash tool description
        let bash_args = json!({ "command": "ls -la" });
        let desc = loop_.get_tool_description("bash", &bash_args);
        assert_eq!(desc, "Execute bash command: ls -la");

        // Test write tool description
        let write_args = json!({ "path": "/tmp/test.txt" });
        let desc = loop_.get_tool_description("write", &write_args);
        assert_eq!(desc, "Write to file: /tmp/test.txt");

        // Test edit tool description
        let edit_args = json!({ "path": "/tmp/test.txt" });
        let desc = loop_.get_tool_description("edit", &edit_args);
        assert_eq!(desc, "Edit file: /tmp/test.txt");

        // Test unknown tool description
        let desc = loop_.get_tool_description("unknown_tool", &json!({}));
        assert_eq!(desc, "Execute tool: unknown_tool");
    }
}