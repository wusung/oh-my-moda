pub mod fs;
pub mod bash;
pub mod read;
pub mod write;
pub mod edit;
pub mod glob;
pub mod grep;
pub mod webfetch;
pub mod mcp;
pub mod sendmessage;

pub use fs::FsTool;
pub use bash::BashTool;
pub use read::ReadTool;
pub use write::WriteTool;
pub use edit::EditTool;
pub use glob::GlobTool;
pub use grep::GrepTool;
pub use webfetch::WebFetchTool;
pub use mcp::McpTool;
pub use sendmessage::SendMessageTool;

use async_trait::async_trait;
use serde_json::{json, Value};
use std::any::Any;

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
}