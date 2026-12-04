use crate::traits::{Generation, GenerationChunk, Model, ToolCall};
use async_trait::async_trait;
use reqwest::Client;
use serde_json::Value;
use std::pin::Pin;
use std::task::{Context, Poll};
use futures::Stream;
use futures::stream::once;

/// The moda model client.
pub struct ModaModel {
    client: Client,
    endpoint: String,
    api_key: Option<String>,
}

impl ModaModel {
    /// Create a new ModaModel instance.
    ///
    /// # Arguments
    ///
    /// * `endpoint` - The base URL for the moda API (e.g., "https://api.moda.ai/v1").
    /// * `api_key` - The API key for authentication. If None, it will be read from the environment variable `MODA_API_KEY`.
    pub fn new(endpoint: String, api_key: Option<String>) -> Self {
        Self {
            client: Client::new(),
            endpoint,
            api_key,
        }
    }

    /// Helper function to get the API key from the instance or environment.
    fn get_api_key(&self) -> Option<String> {
        self.api_key.clone().or_else(|| std::env::var("MODA_API_KEY").ok())
    }
}

#[async_trait]
impl Model for ModaModel {
    async fn generate(
        &self,
        prompt: &str,
        tools: Option<Vec<Value>>,
    ) -> Result<Generation, anyhow::Error> {
        let api_key = self.get_api_key()
            .ok_or_else(|| anyhow::anyhow!("MODA_API_KEY not set"))?;

        let mut messages = Vec::new();
        messages.push(serde_json::json!({
            "role": "user",
            "content": prompt
        }));

        let mut payload = serde_json::json!({
            "model": "moda", // We assume the model is named "moda" in the moda API
            "messages": messages,
            "stream": false
        });

        if let Some(tools) = tools {
            payload["tools"] = serde_json::to_value(tools)?;
            payload["tool_choice"] = serde_json::json!("auto");
        }

        let payload_str = serde_json::to_string(&payload)?;

        let response = self.client
            .post(&format!("{}/chat/completions", self.endpoint))
            .header("Authorization", format!("Bearer {}", api_key))
            .header("Content-Type", "application/json")
            .body(payload_str)
            .send()
            .await?
            .error_for_status()?;

        let response_json: Value = response.json().await?;

        // Extract the text and tool calls from the response.
        let text = response_json["choices"][0]["message"]["content"]
            .as_str()
            .unwrap_or("")
            .to_string();

        let tool_calls = if let Some(calls) = response_json["choices"][0]["message"]["tool_calls"].as_array() {
            calls.iter()
                .map(|call| ToolCall {
                    id: call["id"].as_str().unwrap_or("").to_string(),
                    name: call["function"]["name"].as_str().unwrap_or("").to_string(),
                    args: call["function"]["args"].as_object()
                        .map(|obj| serde_json::to_value(obj).unwrap_or_default())
                        .unwrap_or_else(serde_json::Value::default),
                })
                .collect()
        } else {
            Vec::new()
        };

        Ok(Generation { text, tool_calls })
    }

    async fn stream(
        &self,
        _prompt: &str,
        _tools: Option<Vec<Value>>,
    ) -> Result<Pin<Box<dyn Stream<Item = Result<GenerationChunk, anyhow::Error>> + Send>>, anyhow::Error> {
        // For now, we return an error stream indicating that streaming is not implemented.
        let stream = once(async {
            Err(anyhow::anyhow!("Streaming not implemented"))
        });
        let pin: Pin<Box<dyn Stream<Item = Result<GenerationChunk, anyhow::Error>> + Send>> = Box::pin(stream);
        Ok(pin)
    }
}
