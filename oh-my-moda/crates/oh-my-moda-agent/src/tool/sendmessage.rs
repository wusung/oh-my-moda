use crate::tool::Tool;
use async_trait::async_trait;
use serde_json::{json, Value};
use std::any::Any;
use std::sync::Arc;
use crate::subagent::SubagentManager;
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
}

#[async_trait]
impl Tool for SendMessageTool {
    fn name(&self) -> String {
        "sendmessage".to_string()
    }

    fn description(&self) -> String {
        "Send a message to a subagent. A subagent does not see the text you write in your reply; use this tool to reach it.".to_string()
    }

    /// 對模組／子代理發訊息的工具，Manual 模式免逐次權限詢問（D-095，對標 Claude Code AskUserQuestion／SendMessage／ListAgents）。
    fn requires_permission(&self) -> bool {
        false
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