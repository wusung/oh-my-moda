//! Anthropic Messages SSE 串流解析（自 `generate_with_events` 的 `process_line` 閉包移出；D-048）。
//!
//! 與原閉包相同：每個 `data:` JSON 事件先送 sink，再累積 text／tool_use／usage。
//! D-048 新增：`error` 事件回 Err（[`StreamApiError`]）；沒收到 `message_stop`
//! 就結束時 [`SseAccumulator::finish`] 回 Err，不再回空的 Ok；`stop_reason=max_tokens`
//! （`message_delta.delta.stop_reason`）也回 Err（[`super::sse_error::MaxTokensError`]）。

use super::AnthropicModel;
use super::sse_end::is_interruption;
use super::sse_error::{StreamApiError, check_stop_reason, truncated_stream_error};
use crate::retry::{Attempt, AttemptError, Output};
use crate::stop_reason::StopReason;
use crate::thinking::ThinkingBlock;
use crate::traits::{Generation, ToolCall, Usage};
use async_trait::async_trait;
use futures::StreamExt as _;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

/// 串流累積狀態。
#[derive(Default)]
pub(crate) struct SseAccumulator {
    text: String,
    /// index → thinking／redacted_thinking（D-089）
    thinking_blocks: BTreeMap<i64, ThinkingBlock>,
    /// index → (id, name, partial_json)
    tool_blocks: BTreeMap<i64, (String, String, String)>,
    usage: Option<Usage>,
    stop_reason: Option<String>,
    saw_stop: bool,
    /// 已完成的區塊索引（收到 `content_block_stop`）。任一區塊完成即視為「已輸出」，不重送。
    completed_blocks: BTreeSet<i64>,
}

/// 以事件的 `usage` 更新 `prev`；事件沒有的欄位維持原值。
fn merge_usage(prev: Usage, u: &Value) -> Usage {
    let field = |name: &str, prev: u64| u.get(name).and_then(Value::as_u64).unwrap_or(prev);
    Usage {
        input_tokens: field("input_tokens", prev.input_tokens),
        cache_creation_input_tokens: field("cache_creation_input_tokens", prev.cache_creation_input_tokens),
        cache_read_input_tokens: field("cache_read_input_tokens", prev.cache_read_input_tokens),
        cache_creation: crate::traits::CacheCreation::from_usage(u).unwrap_or(prev.cache_creation),
        output_tokens: field("output_tokens", prev.output_tokens),
        api_duration_ms: field("api_duration_ms", prev.api_duration_ms),
        stop_reason: prev.stop_reason,
    }
}

impl SseAccumulator {
    /// 目前收到的內容（決定可否重試，FR-168-18）：thinking 與文字／tool_use 分開判斷。
    /// 沒有文字也沒有 tool_use → 有 thinking 回 `Thinking`（可重送，最多 2 次），否則 `None`；
    /// 有文字或 tool_use → 有任一區塊完成回 `Started`（不得重送），否則 `PartialText`（連線中斷可重送，FR-168-27）。
    fn output(&self) -> Output {
        if self.text.is_empty() && self.tool_blocks.is_empty() {
            if !self.thinking_blocks.is_empty() {
                return Output::Thinking;
            }
            return Output::None;
        }
        if !self.completed_blocks.is_empty() {
            Output::Started
        } else {
            Output::PartialText
        }
    }

    /// 處理一行 SSE：`event:`、註解、空行略過；只有 `data:` 帶 JSON。
    pub(crate) fn feed_line(
        &mut self,
        line: &str,
        sink: &mut (dyn FnMut(Value) + Send + '_),
    ) -> Result<(), anyhow::Error> {
        let line = line.trim_end_matches(['\n', '\r']);
        let Some(data) = line.strip_prefix("data:") else {
            return Ok(());
        };
        let data = data.trim();
        if data.is_empty() || data == "[DONE]" {
            return Ok(());
        }
        let Ok(event) = serde_json::from_str::<Value>(data) else {
            return Ok(());
        };
        sink(event.clone());
        self.apply(&event)
    }

    fn apply(&mut self, event: &Value) -> Result<(), anyhow::Error> {
        match event.get("type").and_then(Value::as_str) {
            Some("message_start") => {
                if let Some(u) = event.pointer("/message/usage") {
                    self.usage = Some(merge_usage(Usage::default(), u));
                }
            }
            Some("content_block_start") => {
                let index = event.get("index").and_then(Value::as_i64).unwrap_or(-1);
                let block = event.get("content_block").cloned().unwrap_or(Value::Null);
                if block.get("type").and_then(Value::as_str) == Some("tool_use") {
                    let s = |k: &str| block.get(k).and_then(Value::as_str).unwrap_or("").to_string();
                    self.tool_blocks.insert(index, (s("id"), s("name"), String::new()));
                } else if let Some(thinking) = ThinkingBlock::from_content_block(&block) {
                    self.thinking_blocks.insert(index, thinking);
                }
            }
            Some("content_block_stop") => {
                if let Some(index) = event.get("index").and_then(Value::as_i64) {
                    self.completed_blocks.insert(index);
                }
            }
            Some("content_block_delta") => self.apply_delta(event),
            Some("message_delta") => {
                if let Some(r) = event.pointer("/delta/stop_reason").and_then(Value::as_str) {
                    self.stop_reason = Some(r.to_string());
                }
                if let Some(u) = event.get("usage") {
                    self.usage = Some(merge_usage(self.usage.unwrap_or_default(), u));
                }
            }
            Some("message_stop") => self.saw_stop = true,
            Some("error") => {
                let err = StreamApiError::from_event(event, matches!(self.output(), Output::Started | Output::PartialText))
                    .expect("type is error");
                return Err(anyhow::Error::new(err));
            }
            _ => {}
        }
        Ok(())
    }

    fn apply_delta(&mut self, event: &Value) {
        let index = event.get("index").and_then(Value::as_i64).unwrap_or(-1);
        let Some(delta) = event.get("delta") else {
            return;
        };
        match delta.get("type").and_then(Value::as_str) {
            Some("text_delta") => {
                if let Some(t) = delta.get("text").and_then(Value::as_str) {
                    self.text.push_str(t);
                }
            }
            Some("input_json_delta") => {
                let partial = delta.get("partial_json").and_then(Value::as_str);
                if let (Some(partial), Some(entry)) = (partial, self.tool_blocks.get_mut(&index)) {
                    entry.2.push_str(partial);
                }
            }
            _ => {
                if let Some(block) = self.thinking_blocks.get_mut(&index) {
                    block.push_delta(delta);
                }
            }
        }
    }

    /// 串流結束：`stop_reason` 與 `message_stop` 都沒收到，或 `stop_reason=max_tokens`（上限 `max_tokens`）→ Err；
    /// 否則組成 [`Generation`]。
    pub(crate) fn finish(self, max_tokens: u64) -> Result<Generation, anyhow::Error> {
        if !self.saw_stop && self.stop_reason.is_none() {
            return Err(truncated_stream_error());
        }
        check_stop_reason(self.stop_reason.as_deref(), max_tokens)?;
        let stop_reason = self.stop_reason.as_deref().map(StopReason::parse);
        let usage = match (self.usage, stop_reason) {
            (Some(u), r) => Some(Usage { stop_reason: r, ..u }),
            (None, Some(r)) => Some(Usage { stop_reason: Some(r), ..Usage::default() }),
            (None, None) => None,
        };
        let tool_calls = self
            .tool_blocks
            .into_values()
            .map(|(id, name, partial_json)| {
                let args = if partial_json.trim().is_empty() {
                    Value::Object(serde_json::Map::new())
                } else {
                    serde_json::from_str(&partial_json)
                        .unwrap_or_else(|_| json!({"_raw_arguments": partial_json}))
                };
                ToolCall { id, name, args }
            })
            .collect();
        Ok(Generation {
            thinking: self.thinking_blocks.into_values().filter(|b| !b.is_blank()).collect(),
            text: self.text,
            tool_calls,
            usage,
        })
    }

    /// 建立可保留的部分 Generation（不取用 self）：用於 FR-168-28 斷線後保留已完成區塊。
    /// 僅保留 `completed_blocks` 內索引的 tool_use 與 thinking；文字全部保留。
    pub(crate) fn partial(&self) -> Generation {
        let tool_calls = self
            .tool_blocks
            .iter()
            .filter(|(index, _)| self.completed_blocks.contains(index))
            .map(|(_, (id, name, partial_json))| {
                let args = if partial_json.trim().is_empty() {
                    Value::Object(serde_json::Map::new())
                } else {
                    serde_json::from_str(partial_json)
                        .unwrap_or_else(|_| json!({ "_raw_arguments": partial_json }))
                };
                ToolCall { id: id.clone(), name: name.clone(), args }
            })
            .collect();
        Generation {
            thinking: self
                .thinking_blocks
                .iter()
                .filter(|(index, _)| self.completed_blocks.contains(index))
                .filter(|(_, b)| !b.is_blank())
                .map(|(_, b)| b.clone())
                .collect(),
            text: self.text.clone(),
            tool_calls,
            usage: self.usage.clone(),
        }
    }
}

/// 還沒有換行的 `line` 是否已是完整的 `message_stop` 事件；端點可能省略最後的換行（D-244）。
fn is_message_stop(line: &[u8]) -> bool {
    let data = line.strip_prefix(b"data:").filter(|data| data.ends_with(b"}"));
    let event = data.and_then(|data| serde_json::from_slice::<Value>(data).ok());
    event.is_some_and(|event| event["type"] == "message_stop")
}

/// 一次 `/v1/messages` 串流請求。
pub(super) struct StreamAttempt<'a, 's> {
    pub model: &'a AnthropicModel,
    pub api_key: &'a str,
    pub payload: &'a Value,
    pub sink: &'a mut (dyn FnMut(Value) + Send + 's),
    /// 上一次嘗試已收到的內容（決定可否重試、以及是否要送內部重送事件）。
    pub(crate) last_output: Output,
}

#[async_trait]
impl Attempt for StreamAttempt<'_, '_> {
    type Response = Generation;

    async fn send(&mut self) -> Result<Generation, AttemptError> {
        self.last_output = Output::None;
        let response = self.model.send(self.api_key, self.payload, true).await?;
        if super::json_body::is_json_response(&response) {
            return Ok(self.model.read_json_body(response, self.payload).await?);
        }
        let mut acc = SseAccumulator::default();
        let read = self.model.read_sse(response, &mut acc, self.sink).await;
        let output = acc.output();
        self.last_output = output;
        // D-109：已收到 `stop_reason` 才中斷，回應已完整，不算失敗。
        let read = match read {
            Err(e) if acc.stop_reason.is_some() && is_interruption(&e) => Ok(()),
            other => other,
        };
        // FR-168-28：partial() 必須在 finish() 取走 acc 之前先算好；只有連線中斷（read 或 finish 錯誤皆為 is_interruption）
        // 且 output == Started 才保留內容。
        let partial = (output == Output::Started).then(|| acc.partial());
        read.and_then(|()| acc.finish(self.payload["max_tokens"].as_u64().unwrap_or(0)))
            .map_err(|error| {
                let preserved = partial.filter(|_| is_interruption(&error));
                AttemptError { error, output, preserved }
            })
    }

    /// FR-168-27：部分文字但無區塊完成時，確定重送後經 sink 送出內部事件，
    // 讓上層清掉已顯示的部分文字並標示重新開始（AC-168-35）。
    fn on_retry(&mut self) {
        if self.last_output == Output::PartialText {
            (self.sink)(json!({ "type": "_internal_retrying" }));
        }
    }
}

impl AnthropicModel {
    /// 讀取 SSE 本體並累積到 `acc`；收到 `message_stop` 就結束，不等連線關閉（D-244）。
    async fn read_sse(
        &self,
        response: reqwest::Response,
        acc: &mut SseAccumulator,
        sink: &mut (dyn FnMut(Value) + Send + '_),
    ) -> Result<(), anyhow::Error> {
        let host = self.host();
        let mut stream = response.bytes_stream();
        let mut buf: Vec<u8> = Vec::with_capacity(16 * 1024);
        while let Some(chunk) = stream.next().await {
            let bytes = chunk.map_err(|e| self.timeouts.describe("stream read from", &host, &e))?;
            buf.extend_from_slice(&bytes);
            while let Some(pos) = buf.iter().position(|b| *b == b'\n') {
                let line: Vec<u8> = buf.drain(..=pos).collect();
                acc.feed_line(&String::from_utf8_lossy(&line), sink)?;
                if acc.saw_stop {
                    return Ok(());
                }
            }
            if is_message_stop(&buf) {
                break;
            }
        }
        if !buf.is_empty() {
            acc.feed_line(&String::from_utf8_lossy(&buf), sink)?;
        }
        Ok(())
    }
}
