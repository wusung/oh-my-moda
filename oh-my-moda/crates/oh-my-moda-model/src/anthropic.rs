use crate::client_timeouts::ClientTimeouts;
use crate::max_tokens::{fixed_default_max_tokens, resolve_max_tokens};
use crate::retry::{Retrier, RetryPolicy, RetryTimer};
use crate::traits::{Generation, GenerationChunk, Model};
use async_trait::async_trait;
use futures::Stream;
use futures::stream::once;
use reqwest::Client;
use serde_json::{Value, json};
use std::pin::Pin;
use std::time::Duration;
use tokio::time::timeout;

mod json_body;
mod response;
mod sse;
pub mod sse_error;

/// Translate the `prompt` argument (a JSON array of OpenAI-style chat
/// messages, as produced by `AgenticLoop::format_messages_for_openai`) into an
/// Anthropic Messages API request body fragment: `(system, messages)`.
///
/// If `prompt` is not a JSON array of messages, it is treated as a raw user
/// prompt (single user message), preserving the pre-tool-loop behavior.
///
/// Mapping rules:
/// - `system` messages are concatenated into the top-level `system` parameter.
/// - `user` messages become `{role:"user", content:[{type:"text", text}]}`.
/// - `assistant` messages keep text (if any) and become `tool_use` blocks from
///   `tool_calls` (`function.arguments` JSON string is parsed; unparseable
///   arguments are preserved under `_raw_arguments`).
/// - `tool` messages (role `tool`, with `tool_call_id`) become `tool_result`
///   blocks inside a `user` message; consecutive tool results are merged into
///   one user message.
pub(crate) fn translate_prompt(prompt: &str) -> (Option<String>, Vec<Value>) {
    let parsed: Value = match serde_json::from_str(prompt) {
        Ok(v) => v,
        Err(_) => {
            return (
                None,
                vec![json!({"role": "user", "content": [{"type": "text", "text": prompt}]})],
            );
        }
    };
    let arr = match parsed.as_array() {
        Some(a) => a,
        None => {
            return (
                None,
                vec![json!({"role": "user", "content": [{"type": "text", "text": prompt}]})],
            );
        }
    };

    let mut system_parts: Vec<String> = Vec::new();
    let mut messages: Vec<Value> = Vec::new();

    for msg in arr {
        let role = msg.get("role").and_then(Value::as_str).unwrap_or("user");
        match role {
            "system" => {
                if let Some(s) = msg.get("content").and_then(Value::as_str) {
                    if !s.is_empty() {
                        system_parts.push(s.to_string());
                    }
                }
            }
            "assistant" => {
                let mut blocks = crate::thinking::replay_blocks(msg);
                if let Some(text) = msg.get("content").and_then(Value::as_str) {
                    if !text.is_empty() {
                        blocks.push(json!({"type": "text", "text": text}));
                    }
                }
                if let Some(calls) = msg.get("tool_calls").and_then(Value::as_array) {
                    for call in calls {
                        let func = call.get("function").cloned().unwrap_or(Value::Null);
                        let name = func
                            .get("name")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_string();
                        let id = call
                            .get("id")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_string();
                        let input = match func.get("arguments") {
                            Some(Value::String(raw)) => serde_json::from_str::<Value>(raw)
                                .unwrap_or_else(|_| json!({"_raw_arguments": raw})),
                            Some(other) => other.clone(),
                            None => Value::Object(serde_json::Map::new()),
                        };
                        blocks.push(json!({
                            "type": "tool_use",
                            "id": id,
                            "name": name,
                            "input": input,
                        }));
                    }
                }
                if blocks.is_empty() {
                    blocks.push(json!({"type": "text", "text": ""}));
                }
                messages.push(json!({"role": "assistant", "content": blocks}));
            }
            "tool" => {
                let tool_use_id = msg
                    .get("tool_call_id")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string();
                let content = msg
                    .get("content")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string();
                let is_error = msg
                    .get("is_error")
                    .and_then(Value::as_bool)
                    .unwrap_or(false);
                let block = json!({
                    "type": "tool_result",
                    "tool_use_id": tool_use_id,
                    "content": content,
                    "is_error": is_error,
                });
                // Merge consecutive tool results into one user message.
                let merge = matches!(
                    messages.last(),
                    Some(last)
                        if last.get("role").and_then(Value::as_str) == Some("user")
                            && last.get("content").and_then(Value::as_array).map(|a| {
                                !a.is_empty()
                                    && a.iter().all(|b| b.get("type").and_then(Value::as_str) == Some("tool_result"))
                            }).unwrap_or(false)
                );
                if merge {
                    messages
                        .last_mut()
                        .and_then(|m| m.get_mut("content"))
                        .and_then(Value::as_array_mut)
                        .expect("content array checked above")
                        .push(block);
                } else {
                    messages.push(json!({"role": "user", "content": [block]}));
                }
            }
            _ => {
                let text = msg.get("content").and_then(Value::as_str).unwrap_or("");
                let text_block = json!({"type": "text", "text": text});
                // Anthropic requires alternating roles. When injected history ends
                // with a tool_result (or unanswered user) message, the current
                // prompt must ride inside that same user message instead of
                // starting a new one.
                let merged = messages
                    .last_mut()
                    .filter(|m| m.get("role").and_then(Value::as_str) == Some("user"))
                    .and_then(|m| m.get_mut("content"))
                    .and_then(Value::as_array_mut)
                    .map(|arr| {
                        arr.push(text_block.clone());
                        true
                    })
                    .unwrap_or(false);
                if !merged {
                    messages.push(json!({
                        "role": "user",
                        "content": [text_block],
                    }));
                }
            }
        }
    }

    let system = if system_parts.is_empty() {
        None
    } else {
        Some(system_parts.join("\n\n"))
    };
    (system, messages)
}

/// Translate OpenAI-style tool definitions (`{type:"function", function:{...}}`)
/// into Anthropic tool definitions (`{name, description, input_schema}`).
/// Definitions that already carry `input_schema` are passed through unchanged.
pub(crate) fn translate_tools(tools: Vec<Value>) -> Vec<Value> {
    tools
        .into_iter()
        .map(|t| {
            if t.get("input_schema").is_some() {
                return t;
            }
            match t.get("function") {
                Some(f) => json!({
                    "name": f.get("name").cloned().unwrap_or(Value::String("unknown".to_string())),
                    "description": f.get("description").cloned().unwrap_or(Value::String(String::new())),
                    "input_schema": f.get("parameters").cloned().unwrap_or(json!({"type": "object", "properties": {}})),
                }),
                None => t,
            }
        })
        .collect()
}

/// The Anthropic Messages API client.
///
/// `POST {endpoint}/v1/messages` (or `{endpoint}/messages` when the base URL
/// already ends in `/v1`), `x-api-key` + `anthropic-version: 2023-06-01` headers,
/// `max_tokens` 依 [`resolve_max_tokens`]（D-060：明確設定 > 模型清單上限／context/2 > 32000）；
/// [`AnthropicModel::with_default_max_tokens`] 改走固定預設（critique）。
#[derive(Clone)]
pub struct AnthropicModel {
    client: Client,
    endpoint: String,
    api_key: Option<String>,
    /// REQ-221：每次請求重新解析金鑰（設定檔 > 憑證庫 > env），登入／登出同一 session 立即生效。
    key_resolver: Option<KeyResolver>,
    model: String,
    timeouts: ClientTimeouts,
    retry: Retrier,
    /// `Some(n)`：固定預設（只認 `OMMD_MAX_TOKENS`，否則 n）；`None`：主迴圈解析（D-060）。
    fixed_max_tokens: Option<u32>,
    /// D-089：未設 `MAX_THINKING_TOKENS` 時的 thinking 預算；`None` 表示不送 `thinking`。
    default_thinking_budget: Option<u32>,
    /// D-105：一律不送 `thinking`，也不看 `MAX_THINKING_TOKENS`（權限分類器）。
    omit_thinking: bool,
}

/// 每次請求呼叫的金鑰解析器（回傳機密值，呼叫端不得記錄）。
/// `Ok(None)`＝沒有金鑰；`Err`＝不得送出（D-113：未信任專案指定的 endpoint）。
pub type KeyResolver = std::sync::Arc<dyn Fn() -> anyhow::Result<Option<String>> + Send + Sync>;

impl AnthropicModel {
    /// Create a new AnthropicModel.
    ///
    /// * `endpoint` - Base URL, e.g. `http://127.0.0.1:4000` (or with a trailing `/v1`).
    /// * `api_key` - API key; falls back to `OMMD_AUTH_TOKEN` / `OMMD_API_KEY` / `MODA_API_KEY` env vars when `None`
    ///   (the settings layer additionally honors legacy `ANTHROPIC_*` names with a once-per-process warning).
    /// * `model` - Model name sent in the request body.
    ///
    /// D-033：逾時取自 [`ClientTimeouts::from_env`]（連線 10s、閒置讀取 120s，無總時限）。
    pub fn new(endpoint: String, api_key: Option<String>, model: String) -> Self {
        Self::with_timeouts(endpoint, api_key, model, ClientTimeouts::from_env())
    }

    /// 同 [`AnthropicModel::new`]，但明確指定連線／閒置讀取逾時（D-033）。
    pub fn with_timeouts(
        endpoint: String,
        api_key: Option<String>,
        model: String,
        timeouts: ClientTimeouts,
    ) -> Self {
        Self {
            client: timeouts.build_client(),
            endpoint,
            api_key,
            key_resolver: None,
            model,
            timeouts,
            retry: Retrier::from_env(),
            fixed_max_tokens: None,
            default_thinking_budget: None,
            omit_thinking: false,
        }
    }

    /// REQ-221：以解析器取代固定金鑰（`api_key` 為 `None` 時使用；每次請求重新呼叫）。
    /// 設定解析器後不再自行讀環境變數，否則會繞過解析器的拒絕（D-113）。
    pub fn with_key_resolver(mut self, resolver: KeyResolver) -> Self {
        self.key_resolver = Some(resolver);
        self
    }

    /// 無金鑰錯誤（AC-221-02：提示 `ommd auth login`；只含 host，不含憑證）。
    fn missing_key_error(&self) -> anyhow::Error {
        anyhow::anyhow!(
            "no API key configured for model endpoint host {}: run `ommd auth login` (or /login in interactive mode), or set OMMD_AUTH_TOKEN or OMMD_API_KEY",
            self.host()
        )
    }

    /// 固定預設（D-048 critique；D-060 Redo 恢復 rc.11）：只認 `--max-tokens`／`OMMD_MAX_TOKENS`，
    /// 否則用 `max_tokens`；不讀 `CLAUDE_CODE_MAX_OUTPUT_TOKENS`、不抓模型清單。
    pub fn with_default_max_tokens(mut self, max_tokens: u32) -> Self {
        self.fixed_max_tokens = Some(max_tokens);
        self
    }

    /// D-089：未設 `MAX_THINKING_TOKENS` 時的 thinking 預算（settings `alwaysThinkingEnabled`）。
    pub fn with_default_thinking_budget(mut self, budget: Option<u32>) -> Self {
        self.default_thinking_budget = budget;
        self
    }

    /// D-105（FR-180-15）：請求一律不帶 `thinking`，不受 `MAX_THINKING_TOKENS` 影響。
    pub fn without_thinking(mut self) -> Self {
        self.omit_thinking = true;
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

    fn messages_url(&self) -> String {
        let base = self.endpoint.trim_end_matches('/');
        if base.ends_with("/v1") {
            format!("{}/messages", base)
        } else {
            format!("{}/v1/messages", base)
        }
    }

    fn models_url(&self) -> String {
        crate::model_limits::models_url(&self.endpoint)
    }

    /// Host portion of the endpoint, for error messages (never includes credentials).
    fn host(&self) -> String {
        crate::error::endpoint_host(&self.endpoint)
    }

    /// Fetch the model ids offered by the endpoint via `GET {endpoint}/v1/models`
    /// (OpenAI format: `{"data": [{"id": "..."}, ...]}`).
    ///
    /// Same base URL and credentials as the chat endpoint. Error messages
    /// carry the host only, never credentials.
    pub async fn list_models(&self) -> Result<Vec<String>, anyhow::Error> {
        let api_key = self.get_api_key()?;
        let url = self.models_url();
        let host = self.host();
        let response = timeout(
            Duration::from_secs(10),
            self.client
                .get(&url)
                .header("x-api-key", &api_key)
                .header("anthropic-version", "2023-06-01")
                .send(),
        )
        .await
        .map_err(|_| anyhow::anyhow!("timed out fetching model list from {} after 10s", host))?
        .map_err(|e| match crate::tls::redirect_refused(&e) {
            Some(refused) => anyhow::Error::new(refused),
            None => anyhow::anyhow!("failed to fetch model list from {}: {}", host, e),
        })?;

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

    fn get_api_key(&self) -> Result<String, anyhow::Error> {
        let key = match (&self.api_key, &self.key_resolver) {
            (Some(key), _) => Some(key.clone()),
            (None, Some(resolve)) => resolve()?,
            (None, None) => Self::env_api_key(),
        };
        key.ok_or_else(|| self.missing_key_error())
    }

    fn env_api_key() -> Option<String> {
        std::env::var("OMMD_AUTH_TOKEN")
            .ok()
            .filter(|v| !v.is_empty())
            .or_else(|| std::env::var("OMMD_API_KEY").ok().filter(|v| !v.is_empty()))
            .or_else(|| legacy_env("ANTHROPIC_AUTH_TOKEN"))
            .or_else(|| legacy_env("ANTHROPIC_API_KEY"))
            .or_else(|| std::env::var("MODA_API_KEY").ok().filter(|v| !v.is_empty()))
    }
}

/// REQ-184：舊名 `ANTHROPIC_*` 後備（本 crate 不依賴 oh-my-moda-config，故就地實作；
/// 每程序僅警告一次，訊息不含實際值）。新名與統一警告見 `oh_my_moda_config::env`。
fn legacy_env(name: &str) -> Option<String> {
    use std::sync::atomic::{AtomicBool, Ordering};
    static WARNED: AtomicBool = AtomicBool::new(false);
    let value = std::env::var(name).ok().filter(|v| !v.is_empty())?;
    if !WARNED.swap(true, Ordering::SeqCst) {
        eprintln!(
            "warning: 偵測到舊版環境變數（OMD_*／ANTHROPIC_*），已以後備方式套用；\
             請改用 OMMD_* 新名（見 README「相容策略／棄用說明」）"
        );
    }
    Some(value)
}

#[async_trait]
impl Model for AnthropicModel {
    fn max_tool_name_len(&self) -> usize {
        crate::traits::tool_name_limit::ANTHROPIC_MESSAGES
    }

    /// D-049：一律以串流請求累積完整結果（丟棄事件），長生成不會在等回應標頭時
    /// 觸發閒置讀取逾時；錯誤處理與 [`Model::generate_with_events`] 相同（D-048）。
    async fn generate(
        &self,
        prompt: &str,
        tools: Option<Vec<Value>>,
    ) -> Result<Generation, anyhow::Error> {
        self.generate_with_events(prompt, tools, &mut |_| {}).await
    }

    async fn generate_with_events(
        &self,
        prompt: &str,
        tools: Option<Vec<Value>>,
        sink: &mut (dyn FnMut(Value) + Send + '_),
    ) -> Result<Generation, anyhow::Error> {
        let api_key = self.get_api_key()?;

        let max_tokens = match self.fixed_max_tokens {
            Some(default) => fixed_default_max_tokens(default),
            None => resolve_max_tokens(&self.client, &self.endpoint, Some(&api_key), &self.model).await,
        };
        let (system, messages) = translate_prompt(prompt);
        let mut payload = serde_json::json!({
            "model": self.model,
            "max_tokens": max_tokens,
            "messages": messages,
            "stream": true,
        });
        if let Some(system) = system {
            payload["system"] = serde_json::Value::String(system);
        }

        if let Some(tools) = tools {
            payload["tools"] = serde_json::to_value(translate_tools(tools))?;
        }

        if !self.omit_thinking {
            crate::thinking::apply_to_request(&mut payload, max_tokens, self.default_thinking_budget);
        }

        // D-106：暫時性錯誤在尚未輸出文字／tool_use 前重試（兩條路徑共用 `crate::retry`）。
        self.retry.run(sse::StreamAttempt { model: self, api_key: &api_key, payload: &payload, sink }).await
    }

    async fn stream(
        &self,
        _prompt: &str,
        _tools: Option<Vec<Value>>,
    ) -> Result<
        Pin<Box<dyn Stream<Item = Result<GenerationChunk, anyhow::Error>> + Send>>,
        anyhow::Error,
    > {
        let stream = once(async { Err(anyhow::anyhow!("Streaming not implemented")) });
        let pin: Pin<Box<dyn Stream<Item = Result<GenerationChunk, anyhow::Error>> + Send>> =
            Box::pin(stream);
        Ok(pin)
    }

    fn with_model(&self, model: &str) -> Option<std::sync::Arc<dyn Model>> {
        Some(std::sync::Arc::new(AnthropicModel { model: model.to_string(), ..self.clone() }))
    }

    fn with_fallback_next(&self) -> Option<std::sync::Arc<dyn Model>> {
        let mut model = self.clone();
        model.retry.fallback_next = true;
        Some(std::sync::Arc::new(model))
    }

    fn model_name(&self) -> Option<String> {
        Some(self.model.clone())
    }

    fn endpoint(&self) -> Option<&str> {
        Some(&self.endpoint)
    }

    async fn context_window(&self) -> Option<u32> {
        let key = self.get_api_key().ok()?; // endpoint 未受信任時不送請求（D-113），由主請求回報
        crate::model_limits::limits_for(&self.client, &self.endpoint, Some(&key), &self.model).await.context_window
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn translate_raw_text_prompt_becomes_single_user_message() {
        let (system, messages) = translate_prompt("hello world");
        assert_eq!(system, None);
        assert_eq!(
            messages,
            vec![json!({"role": "user", "content": [{"type": "text", "text": "hello world"}]})]
        );
    }

    #[test]
    fn translate_system_and_user_messages() {
        let prompt = serde_json::to_string(&json!([
            {"role": "system", "content": "be brief"},
            {"role": "user", "content": "hi"}
        ]))
        .unwrap();
        let (system, messages) = translate_prompt(&prompt);
        assert_eq!(system.as_deref(), Some("be brief"));
        assert_eq!(messages.len(), 1);
        assert_eq!(messages[0]["role"], "user");
        assert_eq!(messages[0]["content"][0]["text"], "hi");
    }

    #[test]
    fn translate_assistant_tool_calls_and_tool_results() {
        let prompt = serde_json::to_string(&json!([
            {"role": "user", "content": "edit x"},
            {"role": "assistant", "content": "", "tool_calls": [
                {"id": "call_1", "type": "function",
                 "function": {"name": "edit", "arguments": "{\"path\":\"/tmp/x\",\"old_string\":\"foo\",\"new_string\":\"bar\"}"}}
            ]},
            {"role": "tool", "tool_call_id": "call_1", "content": "ok"},
            {"role": "tool", "tool_call_id": "call_2", "content": "{\"error\":\"boom\"}"},
            {"role": "assistant", "content": "done"}
        ]))
        .unwrap();
        let (system, messages) = translate_prompt(&prompt);
        assert!(system.is_none());
        // user, assistant(tool_use), user(tool_result merged x2), assistant(text)
        assert_eq!(messages.len(), 4);
        assert_eq!(messages[1]["content"][0]["type"], "tool_use");
        assert_eq!(messages[1]["content"][0]["id"], "call_1");
        assert_eq!(messages[1]["content"][0]["input"]["path"], "/tmp/x");
        // consecutive tool results merged into ONE user message
        assert_eq!(messages[2]["role"], "user");
        assert_eq!(messages[2]["content"].as_array().unwrap().len(), 2);
        assert_eq!(messages[2]["content"][0]["type"], "tool_result");
        assert_eq!(messages[2]["content"][0]["tool_use_id"], "call_1");
        assert_eq!(messages[2]["content"][1]["tool_use_id"], "call_2");
        assert_eq!(messages[3]["content"][0]["text"], "done");
    }

    #[test]
    fn translate_tools_openai_to_anthropic() {
        let tools = vec![json!({
            "type": "function",
            "function": {
                "name": "read",
                "description": "read a file",
                "parameters": {"type": "object", "properties": {"path": {"type": "string"}}}
            }
        })];
        let out = translate_tools(tools);
        assert_eq!(out[0]["name"], "read");
        assert_eq!(out[0]["description"], "read a file");
        assert_eq!(
            out[0]["input_schema"]["properties"]["path"]["type"],
            "string"
        );
        assert!(out[0].get("type").is_none());
    }

    #[test]
    fn translate_tools_passthrough_input_schema() {
        let tools =
            vec![json!({"name": "x", "description": "y", "input_schema": {"type": "object"}})];
        let out = translate_tools(tools);
        assert_eq!(out[0]["input_schema"]["type"], "object");
    }

    #[test]
    fn translate_unparseable_arguments_preserved() {
        let prompt = serde_json::to_string(&json!([
            {"role": "assistant", "content": "", "tool_calls": [
                {"id": "c1", "type": "function", "function": {"name": "bash", "arguments": "{not json"}}
            ]}
        ]))
        .unwrap();
        let (_, messages) = translate_prompt(&prompt);
        assert_eq!(
            messages[0]["content"][0]["input"]["_raw_arguments"],
            "{not json"
        );
    }
}
