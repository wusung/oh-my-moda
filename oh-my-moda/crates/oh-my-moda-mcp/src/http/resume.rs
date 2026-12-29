//! HTTP SSE 接續（REQ-319 FR-319-22）：回應串流中斷時，以 GET 加 `Last-Event-ID` 接回，
//! 不重送 `tools/call`。總時間由 [`HttpConnection::request`] 的現有 timeout 控管。

use super::{sse, Failure, HttpConnection};
use super::error::with_outcome;
use super::headers::media_type;
use super::idle::within_idle;
use super::session::Session;
use crate::reader::Reply;
use anyhow::anyhow;
use reqwest::header::CONTENT_TYPE;
use serde_json::Value;
use std::time::Duration;

/// 連續幾次接續都沒有收到新的事件 id 就放棄。
const MAX_CONSECUTIVE_NO_NEW_ID: usize = 5;
/// 沒有 `retry` 欄位時預設等候一秒。
const DEFAULT_RETRY_MS: u64 = 1_000;
/// `retry` 的下限與上限（毫秒）。
const MIN_RETRY_MS: u64 = 100;
const MAX_RETRY_MS: u64 = 30_000;

impl HttpConnection {
    /// SSE 串流正常結束或讀取錯誤、尚未收到回應且有上次事件 id 時，以 GET 加
    /// `Last-Event-ID` 接續。放棄時一律回傳 `Failure::Other(no_answer)`，不回傳
    /// `Failure::Status(404, …)`（否則 `send_with_session` 會重新初始化並重送
    /// `tools/call`）。
    ///
    /// `idle` 僅用於初始 POST 的閒置上限；接續期間不另套用，總長由 `request()` 的
    /// `timeout` 控管。
    pub(super) async fn resume_sse(
        &self,
        method: &str,
        id: u64,
        session: &Session,
        _idle: Option<Duration>,
        mut last_event_id: String,
        mut last_retry: Option<u64>,
    ) -> Result<Reply, Failure> {
        let mut retry_ms = last_retry.unwrap_or(DEFAULT_RETRY_MS).clamp(MIN_RETRY_MS, MAX_RETRY_MS);
        let mut consecutive_no_new_id: usize = 0;

        loop {
            // 等待 retry 後才發 GET（伺服器可藉此節流重新連線的頻率）。
            tokio::time::sleep(Duration::from_millis(retry_ms)).await;

            let mut resp = match self.get_sse(session, &last_event_id).send().await {
                Ok(r) => r,
                // 連線失敗：算一次失敗，繼續。
                Err(_) => {
                    consecutive_no_new_id += 1;
                    if consecutive_no_new_id >= MAX_CONSECUTIVE_NO_NEW_ID {
                        return Err(Failure::Other(self.no_answer(method)));
                    }
                    continue;
                }
            };

            if !resp.status().is_success() {
                // 5xx、429：算一次失敗，繼續；其他非 2xx：立刻放棄。
                match resp.status().as_u16() {
                    500..=599 | 429 => {
                        consecutive_no_new_id += 1;
                        if consecutive_no_new_id >= MAX_CONSECUTIVE_NO_NEW_ID {
                            return Err(Failure::Other(self.no_answer(method)));
                        }
                        continue;
                    }
                    _ => return Err(Failure::Other(self.no_answer(method))),
                }
            }

            let content_type = resp
                .headers()
                .get(CONTENT_TYPE)
                .and_then(|v| v.to_str().ok())
                .unwrap_or_default();
            if media_type(content_type) != "text/event-stream" {
                return Err(Failure::Other(self.no_answer(method)));
            }

            // 解析 SSE，直到收到回應或串流結束。
            let (got_new_id, got_reply) = self
                .poll_sse_stream(&mut resp, id, session, &mut last_event_id, &mut retry_ms, method)
                .await?;
            if let Some(reply) = got_reply {
                return Ok(reply);
            }

            // 串流結束、沒收到回應。
            if got_new_id {
                consecutive_no_new_id = 0; // 收到新 id，重新計數
                continue;
            }
            consecutive_no_new_id += 1;
            if consecutive_no_new_id >= MAX_CONSECUTIVE_NO_NEW_ID {
                return Err(Failure::Other(self.no_answer(method)));
            }
        }
    }

    /// 讀取一組 SSE 串流直到收到回覆或串流結束。
    /// 傳回 (是否收到新的事件 id、收到的回覆)。16 MB 以上視為失敗。
    async fn poll_sse_stream(
        &self,
        resp: &mut reqwest::Response,
        id: u64,
        session: &Session,
        last_event_id: &mut String,
        retry_ms: &mut u64,
        method: &str,
    ) -> Result<(bool, Option<Reply>), Failure> {
        let mut parser = sse::Parser::default();
        let mut got_new_id = false;
        let mut got_reply: Option<Reply> = None;
        loop {
            let chunk = match within_idle(None, resp.chunk()).await {
                Ok(Some(c)) => c,
                Ok(None) | Err(_) => break,
            };
            let events = parser.feed(&chunk).map_err(|e| {
                let msg = format!("MCP server '{}': {e}; the call was stopped.", self.server);
                Failure::Other(anyhow!(with_outcome(msg, method)))
            })?;
            for event in events {
                // 只有「新」的事件 id（不同於上次已送的 Last-Event-ID）才重新計數。
                if let Some(event_id) = &event.id {
                    if event_id != last_event_id {
                        *last_event_id = event_id.clone();
                        got_new_id = true;
                    }
                }
                if let Some(retry) = event.retry {
                    *retry_ms = retry.clamp(MIN_RETRY_MS, MAX_RETRY_MS);
                }
                let Ok(value) = serde_json::from_str::<Value>(&event.data) else { continue };
                for frame in super::response::frames(value) {
                    if let Some(reply) = self.handle_frame(&frame, Some(id), session) {
                        got_reply = Some(reply);
                        break;
                    }
                }
                if got_reply.is_some() {
                    break;
                }
            }
            if got_reply.is_some() {
                break;
            }
        }
        Ok((got_new_id, got_reply))
    }

    /// 建立 SSE 接續用的 GET 請求，標頭與 POST 共用 `request_headers`，並加 `Accept: text/event-stream`
    /// 與 `Last-Event-ID`。
    fn get_sse(&self, session: &Session, last_event_id: &str) -> reqwest::RequestBuilder {
        self.client
            .get(self.url.as_str())
            .headers(self.request_headers(session, "text/event-stream", Some(last_event_id)))
    }
}
