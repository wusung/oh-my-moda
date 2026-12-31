use crate::tool::Tool;
use crate::subagent::{IsolationMode, SubagentManager};
use async_trait::async_trait;
use serde_json::{json, Value};
use std::any::Any;
use std::sync::Arc;
use anyhow::{Error, Result};
use uuid::Uuid;

/// Parse an isolation-mode string into an IsolationMode.
fn parse_isolation(value: Option<&str>) -> IsolationMode {
    match value.map(|s| s.to_ascii_lowercase()).as_deref() {
        Some("worktree") => IsolationMode::Worktree,
        Some("remote") => IsolationMode::Remote,
        Some("none") | None => IsolationMode::None,
        Some(other) => {
            oh_my_moda_config::terminal_output::print(|| eprintln!("Warning: unknown isolation mode '{}', defaulting to 'none'", other));
            IsolationMode::None
        }
    }
}

/// Tool for creating a background subagent.
pub struct CreateSubagentTool {
    subagent_manager: Arc<SubagentManager>,
}

impl CreateSubagentTool {
    pub fn new(subagent_manager: Arc<SubagentManager>) -> Self {
        Self { subagent_manager }
    }
}

#[async_trait]
impl Tool for CreateSubagentTool {
    fn name(&self) -> String {
        "create_subagent".to_string()
    }

    fn description(&self) -> String {
        "Create a background subagent of the given agent type. Returns the subagent UUID.".to_string()
    }

    /// 副本管理工具，Manual 模式免逐次權限詢問（D-095，對標 Claude Code Task 系列）。
    fn requires_permission(&self) -> bool {
        false
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "agent_type": { "type": "string", "description": "Name of the agent type to instantiate" },
                "isolation": { "type": "string", "enum": ["none", "worktree", "remote"], "description": "Isolation mode (default: the agent type's default, or 'none')" }
            },
            "required": ["agent_type"],
            "additionalProperties": false
        })
    }

    async fn invoke(&self, args: Value) -> Result<Value, Error> {
        let agent_type = args.get("agent_type")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow::anyhow!("Missing or invalid 'agent_type' parameter"))?;

        let isolation = if args.get("isolation").is_some() {
            Some(parse_isolation(args.get("isolation").and_then(|v| v.as_str())))
        } else {
            None
        };

        let subagent_id = self.subagent_manager.create_subagent(agent_type, isolation)?;
        let subagent = self.subagent_manager.get_subagent(&subagent_id)
            .ok_or_else(|| anyhow::anyhow!("Subagent disappeared after creation"))?;

        Ok(json!({
            "subagent_id": subagent.id,
            "agent_type": subagent.agent_type,
            "isolation": subagent.isolation,
            "status": subagent.status.to_string(),
        }))
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// Tool for listing active subagents.
pub struct ListSubagentsTool {
    subagent_manager: Arc<SubagentManager>,
}

impl ListSubagentsTool {
    pub fn new(subagent_manager: Arc<SubagentManager>) -> Self {
        Self { subagent_manager }
    }

    /// 供 `AgenticLoop::carried` 讀取子代理註冊表（lead 裁決 9）。
    pub(crate) fn subagent_manager(&self) -> &Arc<SubagentManager> {
        &self.subagent_manager
    }
}

#[async_trait]
impl Tool for ListSubagentsTool {
    fn name(&self) -> String {
        "list_subagents".to_string()
    }

    fn description(&self) -> String {
        "List all active (non-terminated) subagents. Returns an array of subagents with id, agent_type, isolation and status.".to_string()
    }

    /// 副本管理工具，Manual 模式免逐次權限詢問（D-095，對標 Claude Code Task 系列）。
    fn requires_permission(&self) -> bool {
        false
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {},
            "additionalProperties": false
        })
    }

    async fn invoke(&self, _args: Value) -> Result<Value, Error> {
        let subagents = self.subagent_manager.list_subagents();
        let items: Vec<Value> = subagents.into_iter().map(|s| {
            json!({
                "id": s.id,
                "agent_type": s.agent_type,
                "isolation": s.isolation,
                "status": s.status.to_string(),
            })
        }).collect();
        Ok(json!({ "subagents": items }))
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// Tool for querying a subagent's status and received messages.
pub struct GetSubagentTool {
    subagent_manager: Arc<SubagentManager>,
}

impl GetSubagentTool {
    pub fn new(subagent_manager: Arc<SubagentManager>) -> Self {
        Self { subagent_manager }
    }
}

#[async_trait]
impl Tool for GetSubagentTool {
    fn name(&self) -> String {
        "get_subagent".to_string()
    }

    fn description(&self) -> String {
        "Get the status of a specific subagent by UUID, including its received messages.".to_string()
    }

    /// 副本管理工具，Manual 模式免逐次權限詢問（D-095，對標 Claude Code Task 系列）。
    fn requires_permission(&self) -> bool {
        false
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "subagent_id": { "type": "string", "description": "UUID of the subagent" }
            },
            "required": ["subagent_id"],
            "additionalProperties": false
        })
    }

    async fn invoke(&self, args: Value) -> Result<Value, Error> {
        let subagent_id = args.get("subagent_id")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow::anyhow!("Missing or invalid 'subagent_id' parameter"))?;
        let id = Uuid::parse_str(subagent_id)
            .map_err(|e| anyhow::anyhow!("Invalid subagent UUID '{}': {}", subagent_id, e))?;

        // get_subagent drains queued messages (Running → Idle) before returning.
        let subagent = self.subagent_manager.get_subagent(&id)
            .ok_or_else(|| anyhow::anyhow!("Subagent not found: {}", id))?;
        let messages = self.subagent_manager.get_messages(&id);

        Ok(json!({
            "id": subagent.id,
            "agent_type": subagent.agent_type,
            "isolation": subagent.isolation,
            "status": subagent.status.to_string(),
            "messages": messages,
            "processed_messages": self.subagent_manager.get_processed_messages(&id),
        }))
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// Tool for terminating a subagent.
pub struct TerminateSubagentTool {
    subagent_manager: Arc<SubagentManager>,
}

impl TerminateSubagentTool {
    pub fn new(subagent_manager: Arc<SubagentManager>) -> Self {
        Self { subagent_manager }
    }
}

#[async_trait]
impl Tool for TerminateSubagentTool {
    fn name(&self) -> String {
        "terminate_subagent".to_string()
    }

    fn description(&self) -> String {
        "Terminate a specific subagent by UUID. The subagent is marked as terminated and will no longer be listed as active.".to_string()
    }

    /// 副本管理工具，Manual 模式免逐次權限詢問（D-095，對標 Claude Code Task 系列）。
    fn requires_permission(&self) -> bool {
        false
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "subagent_id": { "type": "string", "description": "UUID of the subagent to terminate" }
            },
            "required": ["subagent_id"],
            "additionalProperties": false
        })
    }

    async fn invoke(&self, args: Value) -> Result<Value, Error> {
        let subagent_id = args.get("subagent_id")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow::anyhow!("Missing or invalid 'subagent_id' parameter"))?;
        let id = Uuid::parse_str(subagent_id)
            .map_err(|e| anyhow::anyhow!("Invalid subagent UUID '{}': {}", subagent_id, e))?;

        self.subagent_manager.terminate_subagent(&id)?;
        Ok(json!({ "success": true, "subagent_id": id }))
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
