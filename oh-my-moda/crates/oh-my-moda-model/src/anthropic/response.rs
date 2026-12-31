//! Anthropic Messages 單次請求（自 `generate` 移出；D-048）。
//!
//! [`AnthropicModel::send`] 為送出＋HTTP 狀態檢查；[`parse_message`] 解析非串流格式本體
//! （D-049 起僅作為串流請求收到 JSON 本體時的後備，見 `json_body.rs`）。
//! D-048 新增：HTTP 200 但本體為 `{"type":"error",...}` 時回 Err，不再回空的 Ok；
//! `stop_reason=max_tokens` 截斷也回 Err（[`super::sse_error::MaxTokensError`]）。

use super::AnthropicModel;
use super::sse_error::{StreamApiError, check_stop_reason};
use crate::stop_reason::StopReason;
use crate::traits::{Generation, ToolCall, Usage};
use serde_json::Value;

impl AnthropicModel {
    /// 送出 POST /v1/messages；非 2xx 回 [`crate::error::HttpStatusError`]。
    pub(super) async fn send(
        &self,
        api_key: &str,
        payload: &Value,
        stream: bool,
    ) -> Result<reqwest::Response, anyhow::Error> {
        let host = self.host();
        let mut request = self
            .client
            .post(self.messages_url())
            .header("x-api-key", api_key)
            .header("anthropic-version", "2023-06-01")
            .header("content-type", "application/json");
        if stream {
            request = request.header("accept", "text/event-stream");
        }
        let response = self
            .timeouts
            .send(&host, crate::custom_headers::apply(crate::betas::apply(request.json(payload)))?)
            .await?;
        if !response.status().is_success() {
            return Err(crate::error::HttpStatusError::from_response(host, response, &self.timeouts).await.into());
        }
        Ok(response)
    }
}

/// 解析 Messages API 非串流回應；`type=error` 本體或 `stop_reason=max_tokens`（上限 `max_tokens`）→ Err。
pub(crate) fn parse_message(response_json: &Value, max_tokens: u64) -> Result<Generation, anyhow::Error> {
    if let Some(err) = StreamApiError::from_event(response_json, false) {
        return Err(anyhow::Error::new(err));
    }
    check_stop_reason(response_json["stop_reason"].as_str(), max_tokens)?;
    let blocks: &[Value] = response_json["content"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or(&[]);
    // Concatenate all text blocks; tool_use blocks are surfaced via `tool_calls`.
    let text = blocks
        .iter()
        .filter(|b| b["type"].as_str() == Some("text"))
        .filter_map(|b| b["text"].as_str())
        .collect::<Vec<_>>()
        .join("");
    let tool_calls = blocks
        .iter()
        .filter(|b| b["type"].as_str() == Some("tool_use"))
        .map(|b| ToolCall {
            id: b["id"].as_str().unwrap_or("").to_string(),
            name: b["name"].as_str().unwrap_or("").to_string(),
            args: b.get("input").cloned().unwrap_or(Value::Null),
        })
        .collect();
    let stop_reason = response_json["stop_reason"].as_str().map(StopReason::parse);
    let usage = response_json.get("usage").map(|u| Usage {
        input_tokens: u.get("input_tokens").and_then(Value::as_u64).unwrap_or(0),
        cache_creation_input_tokens: u.get("cache_creation_input_tokens").and_then(Value::as_u64).unwrap_or(0),
        cache_read_input_tokens: u.get("cache_read_input_tokens").and_then(Value::as_u64).unwrap_or(0),
        cache_creation: crate::traits::CacheCreation::from_usage(u).unwrap_or_default(),
        output_tokens: u.get("output_tokens").and_then(Value::as_u64).unwrap_or(0),
        api_duration_ms: u.get("api_duration_ms").and_then(Value::as_u64).unwrap_or(0),
        stop_reason,
    });
    // 沒有 usage 但有 stop_reason 時仍保留 stop_reason（token 記為 0）。
    let usage = usage.or_else(|| stop_reason.map(|r| Usage { stop_reason: Some(r), ..Usage::default() }));
    Ok(Generation {
        thinking: crate::thinking::from_content(blocks),
        usage,
        text,
        tool_calls,
    })
}
