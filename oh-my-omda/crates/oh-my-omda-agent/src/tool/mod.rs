pub mod fs;
pub mod bash;

pub use fs::FsTool;
pub use bash::BashTool;

use async_trait::async_trait;
use serde_json::{json, Value};
use std::collections::HashMap;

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
    async fn invoke(&self, args: Value) -> Result<Value, anyhow::Error>;
}
