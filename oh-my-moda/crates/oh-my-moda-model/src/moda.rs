use crate::max_tokens::resolve_max_tokens;
use crate::traits::{Generation, GenerationChunk, Model, ToolCall};
use async_trait::async_trait;
use futures::Stream;
use futures::stream::once;
use reqwest::Client;
use serde_json::Value;
use std::pin::Pin;

mod messages;

/// Parse the `tool_calls` array of a single chat-completion choice.
///
/// Priority for each call's arguments:
/// 1. `function.arguments` as a JSON string (OpenAI wire format) — parsed;
///    a parse failure is a hard error naming the tool and the raw string.
/// 2. `function.arguments` as a JSON object (already decoded) — used as-is.
/// 3. `function.args` (legacy private dialect) — used as-is.
/// 4. Neither — `Value::Null` (existing behavior).
pub(crate) fn parse_tool_calls(choice: &serde_json::Value) -> anyhow::Result<Vec<ToolCall>> {
    let calls = match choice["message"]["tool_calls"].as_array() {
        Some(calls) => calls,
        None => return Ok(Vec::new()),
    };
    let mut parsed = Vec::with_capacity(calls.len());
    for call in calls {
        let id = call["id"].as_str().unwrap_or("").to_string();
        let name = call["function"]["name"].as_str().unwrap_or("").to_string();
        let args = if let Some(arguments) = call["function"].get("arguments") {
            match arguments {
                Value::String(raw) => serde_json::from_str::<Value>(raw).map_err(|e| {
                    anyhow::anyhow!(
                        "invalid JSON in function.arguments for tool '{}': {} (raw: {})",
                        name,
                        e,
                        raw
                    )
                })?,
                other => other.clone(),
            }
        } else if let Some(legacy) = call["function"].get("args") {
            legacy.clone()
        } else {
            Value::Null
        };
        parsed.push(ToolCall { id, name, args });
    }
    Ok(parsed)
}

/// The moda model client.
pub struct ModaModel {
    client: Client,
    endpoint: String,
    api_key: Option<String>,
    /// D-064：未設定時為 `None`（不再寫死 `"moda"`）；送請求前回錯。
    model: Option<String>,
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
            client: crate::tls::model_client(),
            endpoint,
            api_key,
            model: None,
        }
    }

    /// D-064：由呼叫端傳入模型（通常是 `Settings::resolved_model()`）；`None` 表示未設定。
    pub fn with_default_model(mut self, model: Option<String>) -> Self {
        self.model = model.filter(|m| !m.is_empty());
        self
    }

    /// Helper function to get the API key from the instance or environment.
    fn get_api_key(&self) -> Option<String> {
        self.api_key
            .clone()
            .or_else(|| std::env::var("MODA_API_KEY").ok())
    }
}

#[async_trait]
impl Model for ModaModel {
    async fn generate(
        &self,
        prompt: &str,
        tools: Option<Vec<Value>>,
    ) -> Result<Generation, anyhow::Error> {
        let api_key = self
            .get_api_key()
            .ok_or_else(|| anyhow::anyhow!("MODA_API_KEY not set"))?;
        let model = self.model.as_deref().ok_or_else(|| {
            anyhow::anyhow!("no model configured: set OMMD_MODEL, settings model.name, or --model")
        })?;

        let messages = messages::prompt_messages(prompt);

        // D-060：與 anthropic 路徑同一函式（明確設定 > 模型清單上限／context/2 > 32000）。
        let max_tokens =
            resolve_max_tokens(&self.client, &self.endpoint, Some(&api_key), model).await;
        let mut payload = serde_json::json!({
            "model": model,
            "messages": messages,
            "stream": false,
            "max_tokens": max_tokens,
        });

        if let Some(tools) = tools {
            payload["tools"] = serde_json::to_value(tools)?;
            payload["tool_choice"] = serde_json::json!("auto");
        }

        let payload_str = serde_json::to_string(&payload)?;

        let response = self
            .client
            .post(&format!("{}/chat/completions", self.endpoint))
            .header("Authorization", format!("Bearer {}", api_key))
            .header("Content-Type", "application/json")
            .body(payload_str)
            .send()
            .await
            .map_err(|e| match crate::tls::redirect_refused(&e) {
                Some(refused) => anyhow::Error::new(refused),
                None => e.into(),
            })?
            .error_for_status()?;

        let response_json: Value = response.json().await?;

        // Extract the text and tool calls from the response.
        let text = response_json["choices"][0]["message"]["content"]
            .as_str()
            .unwrap_or("")
            .to_string();

        let tool_calls = parse_tool_calls(&response_json["choices"][0])?;

        Ok(Generation {
            thinking: crate::thinking::from_openai_message(&response_json["choices"][0]["message"]),
            usage: None,
            text,
            tool_calls,
        })
    }

    async fn stream(
        &self,
        _prompt: &str,
        _tools: Option<Vec<Value>>,
    ) -> Result<
        Pin<Box<dyn Stream<Item = Result<GenerationChunk, anyhow::Error>> + Send>>,
        anyhow::Error,
    > {
        // For now, we return an error stream indicating that streaming is not implemented.
        let stream = once(async { Err(anyhow::anyhow!("Streaming not implemented")) });
        let pin: Pin<Box<dyn Stream<Item = Result<GenerationChunk, anyhow::Error>> + Send>> =
            Box::pin(stream);
        Ok(pin)
    }

    fn with_model(&self, model: &str) -> Option<std::sync::Arc<dyn Model>> {
        Some(std::sync::Arc::new(ModaModel {
            client: self.client.clone(),
            endpoint: self.endpoint.clone(),
            api_key: self.api_key.clone(),
            model: Some(model.to_string()),
        }))
    }

    fn model_name(&self) -> Option<String> {
        self.model.clone()
    }

    fn endpoint(&self) -> Option<&str> {
        Some(&self.endpoint)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn choice_with_tool_call(function: Value) -> Value {
        json!({
            "message": {
                "role": "assistant",
                "tool_calls": [
                    { "id": "call_1", "type": "function", "function": function }
                ]
            }
        })
    }

    #[test]
    fn parse_arguments_json_string() {
        let choice = choice_with_tool_call(json!({
            "name": "test_tool",
            "arguments": "{\"path\":\"/tmp\"}"
        }));
        let calls = parse_tool_calls(&choice).expect("valid JSON string must parse");
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].id, "call_1");
        assert_eq!(calls[0].name, "test_tool");
        assert_eq!(calls[0].args, json!({"path": "/tmp"}));
    }

    #[test]
    fn parse_arguments_object_passthrough() {
        let choice = choice_with_tool_call(json!({
            "name": "test_tool",
            "arguments": {"path": "/tmp", "n": 3}
        }));
        let calls = parse_tool_calls(&choice).expect("object arguments must pass through");
        assert_eq!(calls[0].args, json!({"path": "/tmp", "n": 3}));
    }

    #[test]
    fn parse_arguments_invalid_string_is_hard_error() {
        let choice = choice_with_tool_call(json!({
            "name": "test_tool",
            "arguments": "{not json"
        }));
        let err = parse_tool_calls(&choice).expect_err("invalid JSON string must be a hard error");
        let msg = err.to_string();
        assert!(
            msg.contains("test_tool"),
            "error must name the tool, got: {msg}"
        );
        assert!(
            msg.contains("{not json"),
            "error must include the raw string, got: {msg}"
        );
    }

    #[test]
    fn parse_arguments_missing_yields_null() {
        let choice = choice_with_tool_call(json!({
            "name": "test_tool"
        }));
        let calls = parse_tool_calls(&choice).expect("missing arguments must not error");
        assert_eq!(calls[0].args, Value::Null);
    }

    #[test]
    fn parse_legacy_args_object_passthrough() {
        let choice = choice_with_tool_call(json!({
            "name": "test_tool",
            "args": {"path": "/tmp", "legacy": true}
        }));
        let calls = parse_tool_calls(&choice).expect("legacy args must pass through");
        assert_eq!(calls[0].args, json!({"path": "/tmp", "legacy": true}));
    }

    #[test]
    fn parse_no_tool_calls_yields_empty() {
        let choice = json!({"message": {"role": "assistant", "content": "hi"}});
        let calls = parse_tool_calls(&choice).expect("no tool_calls must not error");
        assert!(calls.is_empty());
    }
}
