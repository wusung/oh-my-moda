use crate::tool::Tool;
use async_trait::async_trait;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::any::Any;
use std::sync::Arc;
use crate::subagent::{SubagentManager, IsolationMode};
use uuid::Uuid;
use anyhow::{Error, Result};

/// A tool for sending messages to subagents.
pub struct SendMessageTool {
    /// Reference to the subagent manager.
    subagent_manager: Arc<SubagentManager>,
}

impl SendMessageTool {
    /// Create a new SendMessageTool.
    pub fn new(subagent_manager: Arc<SubagentManager>) -> Self {
        Self { subagent_manager }
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

#[async_trait]
impl Tool for SendMessageTool {
    fn name(&self) -> &'static str {
        "sendmessage"
    }

    fn description(&self) -> &'static str {
        "Send a message to a subagent"
    }

    async fn invoke(&self, args: Value) -> Result<Value, Error> {
        let subagent_id = args.get("subagent_id")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow::anyhow!("Missing or invalid 'subagent_id' parameter"))?;

        let message = args.get("message")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow::anyhow!("Missing or invalid 'message' parameter"))?;

        let id = Uuid::parse_str(subagent_id)
            .map_err(|_| anyhow::anyhow!("Invalid UUID format: {}", subagent_id))?;

        // Send the message to the subagent
        self.subagent_manager.send_message(&id, message)?;

        Ok(json!({
            "success": true,
            "message": format!("Message sent to subagent {}", subagent_id)
        }))
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}