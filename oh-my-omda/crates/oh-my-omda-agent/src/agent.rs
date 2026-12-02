use oh_my_omda_model::traits::{Model, Generation};
use crate::tool::Tool;
use crate::AgenticLoop; // Import AgenticLoop from the same crate
use async_trait::async_trait;
use std::collections::HashMap;
use std::sync::Arc;

/// The Agent structure holds the state and tools for the agentic loop.
pub struct Agent {
    /// The model that the agent uses to generate responses.
    pub model: Arc<dyn Model>,
    /// The tools available to the agent, mapped by name.
    pub tools: HashMap<String, Arc<dyn Tool>>,
}

impl Agent {
    /// Create a new Agent with the given model.
    pub fn new(model: Arc<dyn Model>) -> Self {
        Self {
            model,
            tools: HashMap::new(),
        }
    }

    /// Register a tool with the agent.
    pub fn register_tool<T: Tool + 'static>(&mut self, tool: T) {
        self.tools.insert(tool.name().to_string(), Arc::new(tool));
    }

    /// Run the agentic loop with the given prompt.
    /// This function will continue to call the model and execute tools until the model returns a final answer.
    pub async fn run(&mut self, prompt: String) -> Result<String, anyhow::Error> {
        let mut loop_ = AgenticLoop::new(self.model.clone(), self.tools.clone());
        loop_.run(prompt).await
    }
}
