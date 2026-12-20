pub mod fs;
pub mod bash;
pub mod read;
pub mod sandbox;
pub mod write;
pub mod edit;
pub mod glob;
pub mod grep;
pub mod webfetch;
pub mod mcp;
pub mod mcp_events;
pub mod mcp_tool;
pub mod sendmessage;
pub mod subagent;
pub mod todo;
pub mod memory;
pub mod agent;
pub mod enter_plan_mode;
pub mod enter_worktree_tool;
pub mod exit_plan_mode;
pub mod exit_worktree_tool;
pub mod worktree_access;

pub use fs::FsTool;
pub use memory::MemoryTool;
pub use bash::BashTool;
pub use read::ReadTool;
pub use write::WriteTool;
pub use edit::EditTool;
pub use glob::GlobTool;
pub use grep::GrepTool;
pub use webfetch::WebFetchTool;
pub use mcp::{ListMcpResourcesTool, ReadMcpResourceTool};
pub use sendmessage::SendMessageTool;
pub use subagent::{CreateSubagentTool, GetSubagentTool, ListSubagentsTool, TerminateSubagentTool};
pub use todo::{TodoContext, TodoWrite};
pub use agent::AgentTool;
pub use enter_plan_mode::EnterPlanMode;
pub use enter_worktree_tool::EnterWorktreeTool;
pub use exit_plan_mode::ExitPlanMode;
pub use exit_worktree_tool::ExitWorktreeTool;

use async_trait::async_trait;
use serde_json::{json, Value};
use std::any::Any;
use serde_json::{Map};
use std::collections::HashSet;

/// Validates the given arguments against the tool's input schema.
///
/// # Arguments
///
/// * `args` - The arguments to validate.
/// * `schema` - The JSON Schema to validate against.
///
/// # Returns
///
/// `Ok(())` if validation passes, otherwise an error message.
pub fn validate_args(args: &Value, schema: &Value) -> Result<(), String> {
    // Check additionalProperties: false
    if let Some(additional_props) = schema.get("additionalProperties") {
        if additional_props == false {
            let allowed_props: HashSet<String> = schema["properties"]
                .as_object()
                .unwrap_or(&Map::new())
                .keys()
                .cloned()
                .collect();
            for key in args.as_object().unwrap_or(&Map::new()).keys() {
                if !allowed_props.contains(key) {
                    return Err(format!("Unexpected argument: '{}'", key));
                }
            }
        }
    }
    Ok(())
}

/// The trait that defines the interface for a tool.
#[async_trait]
pub trait Tool: Send + Sync {
    /// The name of the tool.
    fn name(&self) -> &'static str;
    /// A description of what the tool does.
    fn description(&self) -> &'static str;
    /// The JSON Schema of the tool's parameters.
    ///
    /// # Returns
    ///
    /// A JSON Value representing the OpenAPI-compatible JSON Schema for the tool's parameters.
    fn input_schema(&self) -> Value {
        // Default implementation returns an empty object schema
        json!({
            "type": "object",
            "properties": {}
        })
    }
    /// Validates the given arguments against the tool's input schema.
    fn validate_args(&self, args: &Value) -> Result<(), String> {
        validate_args(args, &self.input_schema())
    }
    /// Invoke the tool with the given arguments.
    ///
    /// # Arguments
    ///
    /// * `args` - The arguments to pass to the tool, as a JSON object.
    ///
    /// # Returns
    ///
    /// The result of the tool execution, as a JSON value.
    async fn invoke(&self, args: Value) -> anyhow::Result<Value>;
    /// Downcast the tool to a concrete type.
    fn as_any(&self) -> &(dyn Any + 'static);

    /// REQ-071: configure subagent text forwarding on the Agent tool.
    /// Default implementation is a no-op; only `AgentTool` overrides it.
    fn set_forward_subagent_text(
        &mut self,
        _v: bool,
        _forwarder: Option<std::sync::Arc<dyn Fn(serde_json::Value) + Send + Sync>>,
    ) {
    }
}