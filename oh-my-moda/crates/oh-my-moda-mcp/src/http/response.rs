//! 回應讀取（REQ-319 FR-319-02、04、11）。JSON 與 SSE 共用 [`HttpConnection::handle_frame`] 逐則分派。

use super::error::with_outcome;
use super::idle::{within_idle, Stall};
use super::resume::Cursor;
use super::session::Session;
use super::{sse, Failure, HttpConnection, MAX_RESPONSE_BYTES};
use crate::reader::Reply;
use anyhow::anyhow;
use oh_my_moda_model::tls::describe_error;
use serde_json::{json, Value};
use std::time::Duration;

/// 伺服器請求的回覆與取消通知在背景送出；超過這個時間視為失敗（只寫 debug log）。
pub(super) const REPLY_TIMEOUT: Duration = Duration::from_secs(30);

/// 最多讀 `cap` 位元組，邊讀邊計算；超過時停止讀取並標記 `truncated`。
pub(super) struct Captured {
    pub(super) bytes: Vec<u8>,
    pub(super) truncated: bool,
}

/// 每一段內容的等待都受 `idle` 限制（FR-319-09）。
pub(super) async fn read_capped(resp: &mut reqwest::Response, cap: usize, idle: Option<Duration>) -> Result<Captured, Stall> {
    let mut bytes = Vec::new();
    while let Some(chunk) = within_idle(idle, resp.chunk()).await? {
        let room = cap - bytes.len();
        if chunk.len() > room {
            bytes.extend_from_slice(&chunk[..room]);
            return Ok(Captured { bytes, truncated: true });
        }
        bytes.extend_from_slice(&chunk);
    }
    Ok(Captured { bytes, truncated: false })
}

/// 一個 JSON 值可能是單一訊息或批次（陣列）；展開成逐則處理。
pub(super) fn frames(value: Value) -> Vec<Value> {
    match value {
        Value::Array(items) => items,
        single => vec![single],
    }
}

/// 取出 JSON-RPC 回應的結果或錯誤物件。
fn reply_of(frame: &Value) -> Reply {
    match frame.get("error") {
        Some(err) => Err(err.clone()),
        None => Ok(frame.get("result").cloned().unwrap_or(Value::Null)),
    }
}

impl HttpConnection {
    /// 處理一則訊息：通知交給 `deliver`；伺服器請求開背景回覆；同 `id` 的回應回傳；其他略過。
    /// `id` 為 `None` 時不比對回應 id（推送串流用）；伺服器請求（有 method）照常處理。
    pub(super) fn handle_frame(&self, frame: &Value, id: Option<u64>, session: &Session) -> Option<Reply> {
        if let Some(method) = frame.get("method") {
            // 新版連線：串流中的伺服器請求（有 method 又有 id）忽略，不回覆。
            if session.modern {
                return None;
            }
            match frame.get("id") {
                Some(req_id) => self.spawn_answer(req_id, method.as_str().unwrap_or_default(), session),
                None => self.notifications.deliver(method, frame),
            }
            return None;
        }
        let Some(id) = id else { return None };
        if frame["id"].as_u64() == Some(id) && (frame.get("result").is_some() || frame.get("error").is_some()) {
            return Some(reply_of(frame));
        }
        None
    }

    pub(super) async fn read_json(
        &self,
        resp: &mut reqwest::Response,
        method: &str,
        id: u64,
        session: &Session,
        idle: Option<Duration>,
    ) -> Result<Reply, Failure> {
        let captured = read_capped(resp, MAX_RESPONSE_BYTES, idle).await.map_err(|s| self.stall(method, s))?;
        if captured.truncated {
            let msg = format!("MCP server '{}' sent a response to '{method}' larger than 16 MB; the call was stopped.", self.server);
            return Err(Failure::Other(anyhow!(with_outcome(msg, method))));
        }
        let value: Value = serde_json::from_slice(&captured.bytes).map_err(|_| {
            let msg = format!("MCP server '{}' sent invalid JSON for '{method}'.", self.server);
            Failure::Other(anyhow!(with_outcome(msg, method)))
        })?;
        // 整批都處理（通知與伺服器請求不能因為回應先到而漏掉）。
        let mut found = None;
        for frame in frames(value) {
            if let Some(reply) = self.handle_frame(&frame, Some(id), session) {
                found.get_or_insert(reply);
            }
        }
        found.ok_or_else(|| Failure::Other(self.no_answer(method)))
    }

    pub(super) async fn read_sse(
        &self,
        resp: &mut reqwest::Response,
        method: &str,
        id: u64,
        session: &Session,
        idle: Option<Duration>,
    ) -> Result<Reply, Failure> {
        let mut parser = sse::Parser::default();
        let mut cursor = Cursor::default();
        let failure = loop {
            match within_idle(idle, resp.chunk()).await {
                Ok(Some(chunk)) => {
                    if let Some(reply) = self.feed_sse(&mut parser, &chunk, method, id, session, &mut cursor)? {
                        return Ok(reply);
                    }
                }
                Ok(None) => break Failure::Other(self.no_answer(method)),
                Err(stall @ Stall::Http(_)) => break self.stall(method, stall),
                // 閒置逾時不接續。
                Err(stall @ Stall::Idle(_)) => return Err(self.stall(method, stall)),
            }
        };
        // `initialize` 不接續；新版連線無 GET 接續端點；伺服器沒有給過事件 id 就無法接續，維持原本的錯誤。
        if method == "initialize" || session.modern || cursor.last_id.is_none() {
            return Err(failure);
        }
        self.resume_sse(method, id, session, idle, cursor).await
    }

    /// 解析一段 SSE 並處理其中所有事件（回應後面的通知也不能漏掉），同時更新接續位置。
    pub(super) fn feed_sse(
        &self,
        parser: &mut sse::Parser,
        chunk: &[u8],
        method: &str,
        id: u64,
        session: &Session,
        cursor: &mut Cursor,
    ) -> Result<Option<Reply>, Failure> {
        let events = parser.feed(chunk).map_err(|e| {
            let msg = format!("MCP server '{}': {e}; the call was stopped.", self.server);
            Failure::Other(anyhow!(with_outcome(msg, method)))
        })?;
        let mut found = None;
        for event in events {
            cursor.update(&event);
            let Ok(value) = serde_json::from_str::<Value>(&event.data) else { continue };
            for frame in frames(value) {
                if let Some(reply) = self.handle_frame(&frame, Some(id), session) {
                    found.get_or_insert(reply);
                }
            }
        }
        Ok(found)
    }

    /// 回覆伺服器請求（FR-319-04）。在背景送出，不讓等待中的呼叫卡住；失敗或逾時只寫 debug log（不含方法名與本文）。
    fn spawn_answer(&self, id: &Value, method: &str, session: &Session) {
        let reply = match method {
            "ping" => json!({"jsonrpc": "2.0", "id": id, "result": {}}),
            "roots/list" => json!({"jsonrpc": "2.0", "id": id, "result": {"roots": [{"uri": self.roots_uri, "name": "workspace"}]}}),
            _ => json!({"jsonrpc": "2.0", "id": id, "error": {"code": -32601, "message": "Method not found"}}),
        };
        let request = self.post(&reply, session);
        let server = self.server.clone();
        tokio::spawn(async move {
            let problem = match tokio::time::timeout(REPLY_TIMEOUT, request.send()).await {
                Err(_) => "timed out after 30 seconds".to_string(),
                Ok(Err(e)) => describe_error(&e.without_url()),
                Ok(Ok(resp)) if resp.status().is_success() => return,
                Ok(Ok(resp)) => format!("HTTP {}", resp.status().as_u16()),
            };
            oh_my_moda_config::debug::log("mcp", format!("MCP server {server:?}: reply to a server request failed: {problem}"));
        });
    }
}
