use crate::tool::Tool;
use async_trait::async_trait;
use serde_json::{json, Value};
use std::any::Any;
use std::sync::Arc;
use crate::subagent::SubagentManager;
use uuid::Uuid;
use anyhow::{Error, Result};

/// 兩個送訊入口共用的回覆（D-408）：佇列只在子代理啟動時取一次，之後送的訊息沒有人讀，
/// 所以不入佇列。子代理不存在時回原本的錯誤。
pub(crate) fn refusal(manager: &SubagentManager, id: &Uuid) -> Error {
    match manager.get_subagent(id) {
        Some(_) => anyhow::anyhow!("message delivery to a running or finished subagent is not supported yet"),
        None => anyhow::anyhow!("Subagent not found: {}", id),
    }
}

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
        "Sending a message to a running or finished subagent is not supported yet: this tool always returns an error. Put everything a subagent needs in the prompt you start it with.".to_string()
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "subagent_id": {"type": "string", "description": "UUID of the subagent"},
                "message": {"type": "string", "description": "Message text"}
            },
            "required": ["subagent_id", "message"]
        })
    }

    /// 對模組／子代理發訊息的工具，Manual 模式免逐次權限詢問（D-095，對標 Claude Code AskUserQuestion／SendMessage／ListAgents）。
    fn requires_permission(&self) -> bool {
        false
    }

    async fn invoke(&self, args: Value) -> Result<Value, Error> {
        let subagent_id = args.get("subagent_id")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow::anyhow!("Missing or invalid 'subagent_id' parameter"))?;

        args.get("message")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow::anyhow!("Missing or invalid 'message' parameter"))?;

        let id = Uuid::parse_str(subagent_id)
            .map_err(|_| anyhow::anyhow!("Invalid UUID format: {}", subagent_id))?;

        Err(refusal(&self.subagent_manager, &id))
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}