//! Oh-my-omda Skills Crate
//!
//! This crate provides reusable agent skills (tools) that can be shared across the `omd` agent ecosystem.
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
//! oh-my-omda-skills = { path = "../oh-my-omda-skills" }
//! ```
//!
//! In your agent setup:
//!
//! ```rust
//! use oh_my_omda_skills::register_example_tool;
//! use oh_my_omda_agent::agent::Agent;
//! use oh_my_omda_model::moda::ModaModel;
//! use std::sync::Arc;
//!
//! // Load your model (endpoint & API key) as usual.
//! let model = Arc::new(ModaModel::new(
//!     std::env::var("MODA_ENDPOINT").unwrap_or_else(|_| "https://api.moda.ai/v1".to_string()),
//!     Some(std::env::var("MODA_API_KEY").expect("MODA_API_KEY must be set")),
//! ));
//! let mut agent = Agent::new(model);
//!
//! // Register the example tool.
//! oh_my_omda_skills::register_example_tool(&mut agent);
//!
//! // Now you can invoke the tool via the agentic loop or directly:
//! // let result = agent.run("Use the example tool to say hello.".to_string()).await?;
//! ```
//!
//! See the `examples/register_example.rs` for a minimal registration demonstration.
//!
use oh_my_omda_agent::agent::Agent;
use oh_my_omda_agent::tool::{Tool};
use async_trait::async_trait;
use serde_json::{json, Value};
use anyhow::Result;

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
    fn name(&self) -> &'static str {
        "example"
    }

    fn description(&self) -> &'static str {
        "An example tool that echoes back a message. Useful for testing the tool framework."
    }

    async fn invoke(&self, args: Value) -> Result<Value, anyhow::Error> {
        // Expect a "message" field in the arguments.
        let message = args.get("message")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow::anyhow!("Missing or invalid 'message' argument for example tool"))?;

        Ok(json!({ "echo": message }))
    }
}

/// Register the example tool with the given agent.
pub fn register_example_tool(agent: &mut Agent) {
    agent.register_tool(ExampleTool::new());
}