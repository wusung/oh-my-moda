use async_trait::async_trait;
use serde_json::Value;
use std::collections::HashMap;
use futures::Stream;
use std::pin::Pin;

/// The trait that defines the interface for a model.
#[async_trait]
pub trait Model: Send + Sync {
    /// Generate a response from the model given a prompt and optional tools.
    ///
    /// # Arguments
    ///
    /// * `prompt` - The prompt to send to the model.
    /// * `tools` - Optional tools that the model can use. Each tool is a JSON schema.
    ///
    /// # Returns
    ///
    /// A `Generation` struct containing the model's response and any tool calls.
    async fn generate(
        &self,
        prompt: &str,
        tools: Option<Vec<Value>>,
    ) -> Result<Generation, anyhow::Error>;

    /// Generate a response from the model in a streaming fashion.
    ///
    /// # Arguments
    ///
    /// * `prompt` - The prompt to send to the model.
    /// * `tools` - Optional tools that the model can use.
    ///
    /// # Returns
    ///
    /// A stream of `GenerationChunk` structs.
    async fn stream(
        &self,
        prompt: &str,
        tools: Option<Vec<Value>>,
    ) -> Result<Pin<Box<dyn Stream<Item = Result<GenerationChunk, anyhow::Error>> + Send>>, anyhow::Error>;
}

/// The response from a model generation.
#[derive(Debug, Clone)]
pub struct Generation {
    /// The text response from the model.
    pub text: String,
    /// Any tool calls that the model wants to execute.
    pub tool_calls: Vec<ToolCall>,
}

/// A chunk of a streaming response.
#[derive(Debug, Clone)]
pub struct GenerationChunk {
    /// The text chunk from the model.
    pub text: Option<String>,
    /// Any tool calls in this chunk.
    pub tool_calls: Option<Vec<ToolCall>>,
}

/// A tool call that the model wants to execute.
#[derive(Debug, Clone)]
pub struct ToolCall {
    /// The ID of the tool call.
    pub id: String,
    /// The name of the tool to call.
    pub name: String,
    /// The arguments to pass to the tool, as a JSON object.
    pub args: Value,
}
