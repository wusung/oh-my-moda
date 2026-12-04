use crate::tool::{Tool, ToolCall, ToolResult};
use serde_json::Value;
use std::error::Error;
use std::sync::Arc;

pub struct MultiTool {
    tools: Vec<Arc<dyn Tool>>,
}

impl MultiTool {
    pub fn new(tools: Vec<Arc<dyn Tool>>) -> Self {
        Self { tools }
    }

    pub fn execute(&self, calls: Vec<ToolCall>) -> Vec<ToolResult> {
        calls
            .into_iter()
            .map(|call| {
                self.tools
                    .iter()
                    .find(|tool| tool.name() == call.tool)
                    .map_or_else(
                        || ToolResult::error(call.tool, "Tool not found".to_string()),
                        |tool| tool.execute(call.args),
                    )
            })
            .collect()
    }
}