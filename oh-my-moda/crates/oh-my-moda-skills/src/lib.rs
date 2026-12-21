//! Oh-my-moda Skills Crate
//!
//! This crate provides reusable agent skills (tools) that can be shared across the `ommd` agent ecosystem.
//! Each skill is designed to be independent, well‑documented, and easy to register with an `Agent`.
//!
//! ## Example Skill: `example`
//!
//! The `example` tool is a simple echo utility that demonstrates the tool framework.
//! It accepts a JSON argument `{ "message": "your text" }` and returns `{ "echo": "your text" }`.
//!
//! ### Usage
//!
//! Add this crate to your dependencies:
//!
//! ```toml
//! oh-my-moda-skills = { path = "../oh-my-moda-skills" }
//! ```
//!
//! In your agent setup:
//!
//! ```rust
//! use oh_my_moda_skills::register_example_tool;
//! use oh_my_moda_agent::agent::Agent;
//! use oh_my_moda_model::moda::ModaModel;
//! use std::sync::Arc;
//!
//! let model = Arc::new(ModaModel::new(
//!     std::env::var("MODA_ENDPOINT").unwrap_or_else(|_| "https://api.moda.ai/v1".to_string()),
//!     None, // API key omitted for doctest
//! ));
//! // Load default settings for the agent
//! let settings = Arc::new(oh_my_moda_config::settings::Settings::default());
//! let mut agent = Agent::new(model, settings);
//! // Register the example tool.
//! oh_my_moda_skills::register_example_tool(&mut agent);
//! ```
//!
//! See the `examples/register_example.rs` for a minimal registration demonstration.
//!
use anyhow::Result;
use async_trait::async_trait;
use oh_my_moda_agent::{Agent, tool::Tool};
use oh_my_moda_config::settings::Settings;
use serde_json::{Value, json};
use std::any::Any;
use std::sync::Arc;

/// A simple example tool that echoes back the provided message.
#[derive(Debug)]
pub struct ExampleTool;

impl ExampleTool {
    /// Create a new ExampleTool.
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl Tool for ExampleTool {
    fn name(&self) -> String {
         "example".to_string() }

    fn description(&self) -> String {
         "An example tool that echoes back a message. Useful for testing the tool framework.".to_string() }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "message": { "type": "string", "description": "Message to echo" }
            },
            "required": ["message"]
        })
    }

    async fn invoke(&self, args: Value) -> anyhow::Result<Value> {
        let message = args
            .get("message")
            .and_then(|v| v.as_str())
            .ok_or_else(|| {
                anyhow::anyhow!("Missing or invalid 'message' argument for example tool")
            })?;
        Ok(json!({ "echo": message }))
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// Register the example tool with the given agent.
pub fn register_example_tool(agent: &mut Agent) {
    agent.register_tool(ExampleTool::new());
}
