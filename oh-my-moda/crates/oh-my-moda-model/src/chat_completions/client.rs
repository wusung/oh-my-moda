//! Chat Completions 模型：對 OpenAI 相容端點的 `POST /chat/completions` 請求與串流事件轉換（REQ-323 第 1b 批，段二）。
//!
//! 純請求層：不讀金鑰環境變數、不呼叫 `custom_headers::apply`、不呼叫
//! `resolve_max_tokens`、不呼叫 `model_limits::limits_for`。金鑰由
//! `key_resolver` 在每次 `generate_with_events` 開頭解析一次。

use crate::model_gate::ModelGate;
use crate::anthropic::KeyResolver;
use crate::anthropic::json_body::is_json_response;
use crate::anthropic::sse::SseAccumulator;
use crate::anthropic::sse_end::is_interruption;
use crate::chat_completions::protocol::Decoder;
use crate::client_timeouts::ClientTimeouts;
use crate::error::{endpoint_host, provider_http_error, ResponseError};
use crate::retry::{Attempt, AttemptError, Output, Retrier};
use crate::thinking::ThinkingBlock;
use crate::traits::{Generation, Model};
use async_trait::async_trait;
use anyhow::Context as _;
use futures::Stream;
use reqwest::Client;
use serde_json::{Value, json};
use std::pin::Pin;
use std::sync::Arc;

/// Chat Completions 模型實例。
///
/// `client` 由 `timeouts.build_client()` 建立（規則 6），不自行組裝。
#[derive(Clone)]
pub struct ChatCompletionsModel {
    client: Client,
    config: super::config::ChatConfig,
    gate: ModelGate,
    key_resolver: Option<KeyResolver>,
    timeouts: ClientTimeouts,
    retry: Retrier,
    /// 模型清單回報的 context window；只查一次，結果快取在此。
    context_window: Arc<tokio::sync::OnceCell<Option<u32>>>,
}

impl ChatCompletionsModel {
    /// 建立新實例（`ClientTimeouts::from_env()`）。
    pub fn new(config: super::config::ChatConfig, key_resolver: Option<KeyResolver>) -> Self {
        Self::with_timeouts(config, key_resolver, ClientTimeouts::from_env())
    }

    /// 同 `new`，但明確指定連線／閒置讀取逾時。
    pub fn with_timeouts(
        config: super::config::ChatConfig,
        key_resolver: Option<KeyResolver>,
        timeouts: ClientTimeouts,
    ) -> Self {
        Self {
            client: timeouts.build_client(),
            config,
            gate: ModelGate::default(),
            key_resolver,
            timeouts,
            retry: Retrier::from_env(),
            context_window: Arc::new(tokio::sync::OnceCell::new()),
        }
    }

    /// 送出前的封鎖判斷（D-411）。
    pub fn with_model_gate(mut self, gate: ModelGate) -> Self {
        self.gate = gate;
        self
    }

    /// 指定重試策略（測試以 0 延遲注入）。
    pub fn with_retry_policy(mut self, policy: crate::retry::RetryPolicy) -> Self {
        self.retry.policy = policy;
        self
    }

    /// 指定重試的等待與亂數來源（測試用假時鐘）。
    pub fn with_retry_timer(mut self, timer: Arc<dyn crate::retry::RetryTimer>) -> Self {
        self.retry.timer = timer;
        self
    }

    /// 取得供應商的模型清單（`GET {base}/models`），回傳 `data[*].id`。
    /// 沒有 `data` 陣列視為錯誤。
    pub async fn list_models(&self) -> Result<Vec<String>, anyhow::Error> {
        let value = super::models::list_models(&self.client, &self.config, self.key_resolver.as_ref()).await?;
        let data = value
            .get("data")
            .and_then(Value::as_array)
            .ok_or_else(|| anyhow::anyhow!("{}/models 回應沒有 data 陣列", endpoint_host(&self.config.base_url)))?;
        Ok(data
            .iter()
            .filter_map(|item| item.get("id").and_then(Value::as_str).map(String::from))
            .collect())
    }
}

#[async_trait]
impl Model for ChatCompletionsModel {
    fn max_tool_name_len(&self) -> usize {
        crate::traits::tool_name_limit::OPENAI_COMPATIBLE
    }

    fn model_name(&self) -> Option<String> {
        Some(format!("{}/{}", self.config.provider_id, self.config.model))
    }

    fn with_fallback_next(&self) -> Option<Arc<dyn Model>> {
        let mut model = self.clone();
        model.retry.fallback_next = true;
        Some(Arc::new(model))
    }

    async fn context_window(&self) -> Option<u32> {
        if let Some(limit) = self.config.limit_context {
            return Some(limit);
        }
        let cell = self.context_window.clone();
        let value = cell
            .get_or_init(|| {
                Box::pin(async {
                    let list = super::models::list_models(&self.client, &self.config, self.key_resolver.as_ref())
                        .await
                        .ok()?;
                    crate::model_limits::parse_limits(&list, &self.config.model).context_window
                })
            })
            .await;
        *value
    }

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
        let full = format!("{}/{}", self.config.provider_id, self.config.model);
        self.gate.check(&full, &self.config.model)?;
        // 金鑰只在開頭解析一次：無解析器或 Ok(None) → 不帶 Authorization；
        // Err → 直接回錯，不送請求。
        let api_key = self
            .key_resolver
            .as_ref()
            .map(|resolve| resolve())
            .transpose()?
            .flatten();
        let attempt = ChatAttempt {
            model: self,
            api_key: api_key.as_deref(),
            prompt,
            tools: tools.as_deref(),
            sink,
            last_output: Output::None,
        };
        let retry = self.retry.clone();
        retry.run(attempt).await
    }

    async fn stream(
        &self,
        _prompt: &str,
        _tools: Option<Vec<Value>>,
    ) -> Result<
        Pin<Box<dyn Stream<Item = Result<crate::traits::GenerationChunk, anyhow::Error>> + Send>>,
        anyhow::Error,
    > {
        Err(anyhow::anyhow!("Streaming not implemented"))
    }
}

/// 單次 Chat Completions 請求的重試嘗試（比照 `StreamAttempt`）。
struct ChatAttempt<'a, 's> {
    model: &'a ChatCompletionsModel,
    api_key: Option<&'a str>,
    prompt: &'a str,
    tools: Option<&'a [Value]>,
    sink: &'a mut (dyn FnMut(Value) + Send + 's),
    last_output: Output,
}

#[async_trait]
impl<'a, 's> Attempt for ChatAttempt<'a, 's> {
    type Response = Generation;

    async fn send(&mut self) -> Result<Generation, AttemptError> {
        self.last_output = Output::None;
        let (response, max_tokens) = self
            .model
            .request(self.api_key, self.prompt, self.tools)
            .await
            .map_err(|e| self.model.with_provider(e))?;
        let origin = format!(
            "{}/{}",
            &self.model.config.provider_id,
            &self.model.config.model
        );
        let mut chat: Box<dyn Decoder> = self.model.config.protocol.decoder(&origin);
        let mut acc = SseAccumulator::default();
        let read = if is_json_response(&response) {
            self.model
                .read_json(response, &mut *chat, &mut acc, self.sink)
                .await
        } else {
            self.model
                .read_sse(response, &mut *chat, &mut acc, self.sink)
                .await
        };
        // finish_reason 之後才中斷：回應已完整（規則 7）。
        let read = match read {
            Err(e) if (*chat).is_complete() && is_interruption(&e) => Ok(()),
            other => other,
        };
        let read = read.and_then(|()| self.model.emit((*chat).finish(), &mut acc, self.sink));
        let output = acc.output();
        self.last_output = output;
        let partial = (output == Output::Started).then(|| acc.partial());
        read.and_then(|()| self.model.finish(acc, &mut *chat, max_tokens))
            .map_err(|error| {
                let preserved = partial.filter(|_| is_interruption(&error));
                AttemptError {
                    error: self.model.with_provider(error),
                    output,
                    preserved,
                }
            })
    }

    fn on_retry(&mut self) {
        if self.last_output == Output::PartialText {
            (self.sink)(json!({ "type": "_internal_retrying" }));
        }
    }
}

impl ChatCompletionsModel {
    /// 建立請求並送出；非 2xx 回 [`HttpStatusError`]。回傳回應與請求中
    /// 實際帶上的輸出上限（未帶則為 0）。
    async fn request(
        &self,
        api_key: Option<&str>,
        prompt: &str,
        tools: Option<&[Value]>,
    ) -> Result<(reqwest::Response, u64), anyhow::Error> {
        let host = endpoint_host(&self.config.base_url);
        let payload = self.config.protocol.build_request(&self.config, prompt, tools);
        let max_tokens = payload
            .get(self.config.protocol.max_tokens_key(&self.config))
            .and_then(Value::as_u64)
            .unwrap_or(0);
        let url = format!(
            "{}/{}",
            self.config.base_url.trim_end_matches('/'),
            self.config.protocol.path()
        );
        let mut request = self
            .client
            .post(&url)
            .header("content-type", "application/json")
            .header("accept", "text/event-stream");
        if let Some(k) = api_key {
            request = request.bearer_auth(k);
        }
        request = self.config.headers.apply(request, &self.config.version);
        let response = self.timeouts.send(&host, request.json(&payload)).await?;
        if !response.status().is_success() {
            return Err(crate::error::HttpStatusError::from_response(host, response, &self.timeouts)
                .await
                .into());
        }
        Ok((response, max_tokens))
    }

    /// SSE 讀法：以換行切行、最後沒有換行的一行也要處理；每行去掉 `data:`
    /// 後，`[DONE]` 結束；不是合法 JSON 的行略過；其餘交給 `chat.feed` 再 `emit`。
    async fn read_sse(
        &self,
        mut response: reqwest::Response,
        chat: &mut dyn Decoder,
        acc: &mut SseAccumulator,
        sink: &mut (dyn FnMut(Value) + Send + '_),
    ) -> Result<(), anyhow::Error> {
        let host = endpoint_host(&self.config.base_url);
        let mut buf: Vec<u8> = Vec::with_capacity(16 * 1024);
        while let Some(bytes) = self.timeouts.idle("stream read from", &host, response.chunk()).await? {
            buf.extend_from_slice(&bytes);
            while let Some(pos) = buf.iter().position(|b| *b == b'\n') {
                let line: Vec<u8> = buf.drain(..=pos).collect();
                if self.feed_sse_line(&line, chat, acc, sink)? {
                    return Ok(());
                }
            }
        }
        if !buf.is_empty() && self.feed_sse_line(&buf, chat, acc, sink)? {
            return Ok(());
        }
        Ok(())
    }

    /// 收到 `[DONE]` 回傳 `true`，呼叫端應停止讀取；否則 `false`。
    fn feed_sse_line(
        &self,
        line: &[u8],
        chat: &mut dyn Decoder,
        acc: &mut SseAccumulator,
        sink: &mut (dyn FnMut(Value) + Send + '_),
    ) -> Result<bool, anyhow::Error> {
        let text = String::from_utf8_lossy(line);
        let Some(data) = text.strip_prefix("data:") else {
            return Ok(false);
        };
        let data = data.trim();
        if data.is_empty() {
            return Ok(false);
        }
        if data == "[DONE]" {
            return Ok(true);
        }
        let Ok(event) = serde_json::from_str::<Value>(data) else {
            return Ok(false);
        };
        let events = chat.feed(&event);
        self.emit(events, acc, sink)?;
        Ok(false)
    }

    /// JSON 本體：讀完後整份交給 `chat.feed` 再 `emit`。`{"error": …}` 會由
    /// `feed` 轉成錯誤事件。讀完而 `chat.is_complete()` 為 `false` 且沒有
    /// 錯誤時，以 [`ResponseError`] 回「回應沒有 finish_reason」，不重試。
    async fn read_json(
        &self,
        response: reqwest::Response,
        chat: &mut dyn Decoder,
        acc: &mut SseAccumulator,
        sink: &mut (dyn FnMut(Value) + Send + '_),
    ) -> Result<(), anyhow::Error> {
        let host = endpoint_host(&self.config.base_url);
        let value = self.timeouts.read_json(&host, response).await?;
        let events = chat.feed(&value);
        self.emit(events, acc, sink)?;
        if !chat.is_complete() {
            return Err(anyhow::Error::new(ResponseError("回應沒有 finish_reason".to_string())));
        }
        Ok(())
    }

    /// 每個事件以 `acc.feed_line(&format!("data: {event}"), sink)` 餵入；
    /// `feed_line` 已經會送 sink，不自己再送一次。
    fn emit(
        &self,
        events: Vec<Value>,
        acc: &mut SseAccumulator,
        sink: &mut (dyn FnMut(Value) + Send + '_),
    ) -> Result<(), anyhow::Error> {
        for event in events {
            let line = format!("data: {}\n\n", event);
            acc.feed_line(&line, sink)?;
        }
        Ok(())
    }

    /// 規則 13：請求有帶上限 → `acc.finish(上限)`；沒帶上限而停止原因是
    /// `length` → 回「供應商輸出上限」錯誤，不可重試。
    ///
    /// Responses 協定：`finish` 成功後，把 `chat.items()` 非空的供應商輸出項目
    /// 掛到 `generation.thinking` 最後；中斷時不加。
    fn finish(
        &self,
        acc: SseAccumulator,
        chat: &mut dyn Decoder,
        max_tokens: u64,
    ) -> Result<Generation, anyhow::Error> {
        if max_tokens == 0 && chat.hit_length_limit() {
            return Err(anyhow::Error::new(ResponseError(
                "the response stopped at the provider's output token limit (finish_reason=length); set OMMD_MAX_TOKENS or the model's limit.output".to_string(),
            )));
        }
        let mut generation = acc.finish(max_tokens)?;
        for value in chat.items() {
            if let Ok(block) = serde_json::from_value::<ThinkingBlock>(value) {
                generation.thinking.push(block);
            }
        }
        Ok(generation)
    }

    /// 用 `error.context(…)` 加上供應商 id；HTTP 錯誤只附本文摘要（避免
    /// `error.to_string()` 與摘要重複），保留原錯誤型別於鏈中（不可用
    /// `anyhow!("{error}")`，否則重試失效）。
    fn with_provider(&self, error: anyhow::Error) -> anyhow::Error {
        let host = endpoint_host(&self.config.base_url);
        let status = crate::error::http_status_of(&error);
        let detail = if let Some(e) = error.downcast_ref::<crate::error::HttpStatusError>() {
            e.snippet.clone()
        } else {
            error.to_string()
        };
        let message = provider_http_error(
            &host,
            &self.config.provider_id,
            status,
            &detail,
            &self.config.key_source,
        );
        Result::<Generation, anyhow::Error>::Err(error)
            .context(message)
            .unwrap_err()
    }
}
