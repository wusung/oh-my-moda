use crate::anthropic::KeyResolver;
use crate::client_timeouts::ClientTimeouts;
use crate::error::{HttpStatusError, endpoint_host};
use crate::max_tokens::resolve_max_tokens;
use crate::model_gate::ModelGate;
use crate::model_overrides::ModelOverrides;
use crate::retry::{Attempt, AttemptError, Retrier, RetryPolicy, RetryTimer};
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
#[derive(Clone)]
pub struct ModaModel {
    client: Client,
    endpoint: String,
    api_key: Option<String>,
    /// D-113：每次請求重新解析並檢查金鑰。
    key_resolver: Option<KeyResolver>,
    /// D-064：未設定時為 `None`（不再寫死 `"moda"`）；送請求前回錯。
    model: Option<String>,
    overrides: ModelOverrides,
    gate: ModelGate,
    timeouts: ClientTimeouts,
    retry: Retrier,
}

impl ModaModel {
    /// Create a new ModaModel instance.
    ///
    /// # Arguments
    ///
    /// * `endpoint` - The base URL for the moda API (e.g., "https://api.moda.ai/v1").
    /// * `api_key` - The API key for authentication. `None` requires [`ModaModel::with_key_resolver`]; keys are never read from the environment here (D-242).
    ///
    /// D-106：連線／閒置讀取逾時與 anthropic 路徑相同（[`ClientTimeouts::from_env`]）。
    pub fn new(endpoint: String, api_key: Option<String>) -> Self {
        Self::with_timeouts(endpoint, api_key, ClientTimeouts::from_env())
    }

    /// 同 [`ModaModel::new`]，但明確指定連線／閒置讀取逾時。
    pub fn with_timeouts(endpoint: String, api_key: Option<String>, timeouts: ClientTimeouts) -> Self {
        Self {
            client: timeouts.build_client(),
            endpoint,
            api_key,
            key_resolver: None,
            model: None,
            overrides: ModelOverrides::default(),
            gate: ModelGate::default(),
            timeouts,
            retry: Retrier::from_env(),
        }
    }

    /// 以解析器取代固定金鑰（`api_key` 為 `None` 時使用），同 `AnthropicModel::with_key_resolver`。
    pub fn with_key_resolver(mut self, resolver: KeyResolver) -> Self {
        self.key_resolver = Some(resolver);
        self
    }

    /// 指定重試策略（D-106；測試以 0 延遲注入）。
    pub fn with_retry_policy(mut self, policy: RetryPolicy) -> Self {
        self.retry.policy = policy;
        self
    }

    /// 指定重試的等待與亂數來源（測試用假時鐘）。
    pub fn with_retry_timer(mut self, timer: std::sync::Arc<dyn RetryTimer>) -> Self {
        self.retry.timer = timer;
        self
    }

    /// 模型名稱與送出 ID 的對應（REQ-177），同 `AnthropicModel::with_model_overrides`。
    pub fn with_model_overrides(mut self, overrides: ModelOverrides) -> Self {
        self.overrides = overrides;
        self
    }

    /// 送出前的封鎖判斷（D-411）。
    pub fn with_model_gate(mut self, gate: ModelGate) -> Self {
        self.gate = gate;
        self
    }

    /// D-064：由呼叫端傳入模型（通常是 `Settings::resolved_model()`）；`None` 表示未設定。
    pub fn with_default_model(mut self, model: Option<String>) -> Self {
        self.model = model.filter(|m| !m.is_empty());
        self
    }

    /// The fixed key, or the one from the resolver.
    fn get_api_key(&self) -> Result<String, anyhow::Error> {
        let key = match (&self.api_key, &self.key_resolver) {
            (Some(key), _) => Some(key.clone()),
            (None, Some(resolve)) => resolve()?,
            (None, None) => None,
        };
        key.ok_or_else(|| crate::error::missing_key(&self.endpoint))
    }
}

/// 一次 `/chat/completions` 請求：送出並讀完回應本體。
struct ChatAttempt<'a> {
    model: &'a ModaModel,
    api_key: &'a str,
    body: &'a str,
}

#[async_trait]
impl Attempt for ChatAttempt<'_> {
    type Response = Value;

    async fn send(&mut self) -> Result<Value, AttemptError> {
        let host = endpoint_host(&self.model.endpoint);
        Ok(self.model.timeouts.non_streaming(&host, self.exchange(&host)).await?)
    }
}

impl ChatAttempt<'_> {
    /// 送出請求並讀完回應本體。
    async fn exchange(&self, host: &str) -> Result<Value, anyhow::Error> {
        let ModaModel { client, endpoint, timeouts, .. } = self.model;
        let request = client
            .post(format!("{endpoint}/chat/completions"))
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Content-Type", "application/json")
            .body(self.body.to_string());
        let response = timeouts.send(host, crate::custom_headers::apply(request)?).await?;
        if !response.status().is_success() {
            return Err(HttpStatusError::from_response(host.to_string(), response, timeouts).await.into());
        }
        timeouts.read_json(host, response).await
    }
}

#[async_trait]
impl Model for ModaModel {
    async fn generate(
        &self,
        prompt: &str,
        tools: Option<Vec<Value>>,
    ) -> Result<Generation, anyhow::Error> {
        let model = self.model.as_deref().ok_or_else(|| {
            anyhow::anyhow!("no model configured: set OMMD_MODEL, settings \"model\": \"<模型名稱>\", or --model")
        })?;
        // 封鎖判斷先於取金鑰：沒有金鑰時也要回報封鎖（D-411）。
        self.gate.check_builtin(model, self.overrides.wire(model))?;
        let api_key = self.get_api_key()?;
        let model = self.overrides.wire_for_request(model);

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

        let response_json = self
            .retry
            .run(ChatAttempt { model: self, api_key: &api_key, body: &payload_str })
            .await?;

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
        Some(std::sync::Arc::new(ModaModel { model: Some(model.to_string()), ..self.clone() }))
    }

    fn with_fallback_next(&self) -> Option<std::sync::Arc<dyn Model>> {
        let mut model = self.clone();
        model.retry.fallback_next = true;
        Some(std::sync::Arc::new(model))
    }

    fn model_name(&self) -> Option<String> {
        self.model.clone()
    }

    fn endpoint(&self) -> Option<&str> {
        Some(&self.endpoint)
    }

    async fn context_window(&self) -> Option<u32> {
        let key = self.get_api_key().ok()?; // endpoint 未受信任時不送請求（D-113），由主請求回報
        let model = self.overrides.wire(self.model.as_deref()?);
        crate::model_limits::limits_for(&self.client, &self.endpoint, Some(&key), model).await.context_window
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
