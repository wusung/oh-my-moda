use crate::traits::{Generation, GenerationChunk, Model, ToolCall};
use async_trait::async_trait;
use futures::stream::once;
use futures::Stream;
use reqwest::Client;
use serde_json::Value;
use std::pin::Pin;

/// The Anthropic Messages API client.
///
/// `POST {endpoint}/v1/messages` (or `{endpoint}/messages` when the base URL
/// already ends in `/v1`), `x-api-key` + `anthropic-version: 2023-06-01` headers,
/// `max_tokens` fixed at 4096 (required by the Messages API).
pub struct AnthropicModel {
    client: Client,
    endpoint: String,
    api_key: Option<String>,
    model: String,
}

impl AnthropicModel {
    /// Create a new AnthropicModel.
    ///
    /// * `endpoint` - Base URL, e.g. `http://127.0.0.1:4000` (or with a trailing `/v1`).
    /// * `api_key` - API key; falls back to `ANTHROPIC_AUTH_TOKEN` / `ANTHROPIC_API_KEY` / `MODA_API_KEY` env vars when `None`.
    /// * `model` - Model name sent in the request body.
    pub fn new(endpoint: String, api_key: Option<String>, model: String) -> Self {
        Self {
            client: Client::new(),
            endpoint,
            api_key,
            model,
        }
    }

    fn messages_url(&self) -> String {
        let base = self.endpoint.trim_end_matches('/');
        if base.ends_with("/v1") {
            format!("{}/messages", base)
        } else {
            format!("{}/v1/messages", base)
        }
    }

    fn models_url(&self) -> String {
        let base = self.endpoint.trim_end_matches('/');
        if base.ends_with("/v1") {
            format!("{}/models", base)
        } else {
            format!("{}/v1/models", base)
        }
    }

    /// Host portion of the endpoint, for error messages (never includes credentials).
    fn host(&self) -> String {
        let base = self.endpoint.trim_end_matches('/');
        match reqwest::Url::parse(base) {
            Ok(u) => u.host_str().map(|h| h.to_string()).unwrap_or_else(|| base.to_string()),
            Err(_) => base.to_string(),
        }
    }

    /// Fetch the model ids offered by the endpoint via `GET {endpoint}/v1/models`
    /// (OpenAI format: `{"data": [{"id": "..."}, ...]}`).
    ///
    /// Same base URL and credentials as the chat endpoint. Error messages
    /// carry the host only, never credentials.
    pub async fn list_models(&self) -> Result<Vec<String>, anyhow::Error> {
        let api_key = self.get_api_key().ok_or_else(|| {
            anyhow::anyhow!(
                "no API key configured for model endpoint host {}: set model.api_key, ANTHROPIC_AUTH_TOKEN or ANTHROPIC_API_KEY",
                self.host()
            )
        })?;
        let url = self.models_url();
        let host = self.host();
        let response = self
            .client
            .get(&url)
            .header("x-api-key", &api_key)
            .header("anthropic-version", "2023-06-01")
            .send()
            .await
            .map_err(|e| anyhow::anyhow!("failed to fetch model list from {}: {}", host, e))?;

        let status = response.status();
        if !status.is_success() {
            let body = response.text().await.unwrap_or_default();
            let snippet: String = body.chars().take(200).collect();
            return Err(anyhow::anyhow!(
                "model endpoint {} returned HTTP {} for /v1/models: {}",
                host,
                status.as_u16(),
                snippet
            ));
        }

        let json: Value = response
            .json()
            .await
            .map_err(|e| anyhow::anyhow!("failed to parse model list from {}: {}", host, e))?;
        match json.get("data").and_then(Value::as_array) {
            Some(items) => Ok(items
                .iter()
                .filter_map(|m| m.get("id").and_then(Value::as_str).map(str::to_string))
                .collect()),
            None => Err(anyhow::anyhow!(
                "unexpected model list response from {}: missing \"data\" array",
                host
            )),
        }
    }

    fn get_api_key(&self) -> Option<String> {
        self.api_key
            .clone()
            .or_else(|| std::env::var("ANTHROPIC_AUTH_TOKEN").ok().filter(|v| !v.is_empty()))
            .or_else(|| std::env::var("ANTHROPIC_API_KEY").ok().filter(|v| !v.is_empty()))
            .or_else(|| std::env::var("MODA_API_KEY").ok().filter(|v| !v.is_empty()))
    }
}

#[async_trait]
impl Model for AnthropicModel {
    async fn generate(
        &self,
        prompt: &str,
        tools: Option<Vec<Value>>,
    ) -> Result<Generation, anyhow::Error> {
        let api_key = self.get_api_key().ok_or_else(|| {
            anyhow::anyhow!(
                "no API key configured for model endpoint host {}: set model.api_key, ANTHROPIC_AUTH_TOKEN or ANTHROPIC_API_KEY",
                self.host()
            )
        })?;

        let mut payload = serde_json::json!({
            "model": self.model,
            "max_tokens": 4096,
            "messages": [
                { "role": "user", "content": prompt }
            ]
        });

        if let Some(tools) = tools {
            payload["tools"] = serde_json::to_value(tools)?;
        }

        let url = self.messages_url();
        let host = self.host();

        let response = self
            .client
            .post(&url)
            .header("x-api-key", &api_key)
            .header("anthropic-version", "2023-06-01")
            .header("content-type", "application/json")
            .json(&payload)
            .send()
            .await
            .map_err(|e| anyhow::anyhow!("request to {} failed: {}", host, e))?;

        let status = response.status();
        if !status.is_success() {
            let body = response.text().await.unwrap_or_default();
            let snippet: String = body.chars().take(200).collect();
            return Err(anyhow::anyhow!(
                "model endpoint {} returned HTTP {}: {}",
                host,
                status.as_u16(),
                snippet
            ));
        }

        let response_json: Value = response
            .json()
            .await
            .map_err(|e| anyhow::anyhow!("failed to parse response from {}: {}", host, e))?;

        // Concatenate all text blocks; ignore tool_use blocks for now (BOOT-2).
        let text = response_json["content"]
            .as_array()
            .map(|blocks| {
                blocks
                    .iter()
                    .filter(|b| b["type"].as_str() == Some("text"))
                    .filter_map(|b| b["text"].as_str())
                    .collect::<Vec<_>>()
                    .join("")
            })
            .unwrap_or_default();

        let tool_calls: Vec<ToolCall> = response_json["content"]
            .as_array()
            .map(|blocks| {
                blocks
                    .iter()
                    .filter(|b| b["type"].as_str() == Some("tool_use"))
                    .map(|b| ToolCall {
                        id: b["id"].as_str().unwrap_or("").to_string(),
                        name: b["name"].as_str().unwrap_or("").to_string(),
                        args: b.get("input").cloned().unwrap_or(Value::Null),
                    })
                    .collect()
            })
            .unwrap_or_default();

        Ok(Generation { text, tool_calls })
    }

    async fn stream(
        &self,
        _prompt: &str,
        _tools: Option<Vec<Value>>,
    ) -> Result<Pin<Box<dyn Stream<Item = Result<GenerationChunk, anyhow::Error>> + Send>>, anyhow::Error> {
        let stream = once(async {
            Err(anyhow::anyhow!("Streaming not implemented"))
        });
        let pin: Pin<Box<dyn Stream<Item = Result<GenerationChunk, anyhow::Error>> + Send>> =
            Box::pin(stream);
        Ok(pin)
    }
}
