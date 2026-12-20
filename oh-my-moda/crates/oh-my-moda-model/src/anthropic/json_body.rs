//! D-049：串流請求收到非 SSE 的 JSON 本體時的後備解析。
//!
//! `generate()` 一律以 `stream: true` 送出（對標 Claude Code：長生成時事件持續抵達，
//! 只有事件間隔超過閒置讀取逾時才失敗）。若後端或代理忽略 `stream` 而回
//! `application/json`，改以非串流格式解析；錯誤處理沿用 [`super::response::parse_message`]
//! （`type=error` 本體、`stop_reason=max_tokens` → Err，D-048）。

use super::AnthropicModel;
use super::response::parse_message;
use crate::traits::Generation;
use serde_json::Value;

/// 回應的 Content-Type 為 JSON（非 `text/event-stream`）。
pub(super) fn is_json_response(response: &reqwest::Response) -> bool {
    response
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|ct| ct.to_ascii_lowercase().contains("json"))
}

impl AnthropicModel {
    /// 讀完 JSON 本體並以非串流格式解析。
    pub(super) async fn read_json_body(
        &self,
        response: reqwest::Response,
        payload: &Value,
    ) -> Result<Generation, anyhow::Error> {
        let response_json: Value = response
            .json()
            .await
            .map_err(|e| self.timeouts.describe_body(&self.host(), &e))?;
        parse_message(&response_json, payload["max_tokens"].as_u64().unwrap_or(0))
    }
}
