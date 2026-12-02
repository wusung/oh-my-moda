use oh_my_omda_model::traits::{Model, Generation, GenerationChunk, ToolCall};
use crate::tool::Tool;
use async_trait::async_trait;
use std::collections::HashMap;
use std::sync::Arc;
use serde_json::{json, Value};

/// The AgenticLoop struct holds the model and tools and runs the loop.
pub struct AgenticLoop {
    /// The model that the agent uses to generate responses.
    pub model: Arc<dyn Model>,
    /// The tools available to the agent, mapped by name.
    pub tools: HashMap<String, Arc<dyn Tool>>,
}

impl AgenticLoop {
    /// Create a new AgenticLoop with the given model and tools.
    pub fn new(
        model: Arc<dyn Model>,
        tools: HashMap<String, Arc<dyn Tool>>,
    ) -> Self {
        Self { model, tools }
    }

    /// Run the agentic loop with the given prompt.
    /// This function will continue to call the model and execute tools until the model returns a final answer.
    pub async fn run(&mut self, prompt: String) -> Result<String, anyhow::Error> {
        let mut messages = vec![
            Generation {
                text: prompt,
                tool_calls: Vec::new(),
            }
        ];

        // We'll set a maximum number of iterations to avoid infinite loops.
        let max_iterations = 10;
        for _ in 0..max_iterations {
            // Flatten the messages into a single prompt for the model.
            // In a real implementation, we would format the messages according to the model's expected format.
            // For simplicity, we just concatenate the text of each message.
            let prompt = messages.iter()
                .map(|m| m.text.clone())
                .collect::<Vec<String>>()
                .join("\n\n");

            // Generate a response from the model.
            let generation = self.model.generate(&prompt, None).await?;

            // If the model returned tool calls, we execute them and add the results to the messages.
            if !generation.tool_calls.is_empty() {
                let mut tool_results = Vec::new();
                for tool_call in generation.tool_calls {
                    if let Some(tool) = self.tools.get(&tool_call.name) {
                        let result = tool.invoke(tool_call.args).await?;
                        tool_results.push(format!("Tool {} result: {}", tool_call.name, result));
                    } else {
                        tool_results.push(format!("Tool {} not found", tool_call.name));
                    }
                }
                // Add the tool results as a new message.
                messages.push(Generation {
                    text: tool_results.join("\n"),
                    tool_calls: Vec::new(),
                });
            } else {
                // No tool calls, we assume the model has returned a final answer.
                return Ok(generation.text);
            }
        }

        Err(anyhow::anyhow!("Agentic loop exceeded maximum iterations"))
    }
}
