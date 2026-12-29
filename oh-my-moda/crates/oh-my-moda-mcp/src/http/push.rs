//! MCP 推送串流（REQ-319 FR-319-21）：初始化後開一條 GET，接收 `list_changed` 等通知。
//! 只由 `McpClient::start_background()` 在連線成功後啟動；背景工作只持有連線的
//! `Weak`，等待網路或計時期間不持有 `Arc`，否則連線永遠不會釋放。

use super::{sse, HttpConnection};
use super::headers::media_type;
use super::idle::within_idle;
use crate::reader::Reply;
use reqwest::header::CONTENT_TYPE;
use serde_json::Value;
use std::sync::Arc;
use std::time::Duration;

/// 重連間隔（秒）：1、2、4、8、16、30、30…
const RECONNECT_INTERVALS: &[u64] = &[1, 2, 4, 8, 16, 30];

/// 啟動推送串流背景工作，並把 `AbortHandle` 存進連線（shutdown / Drop 中止）。
pub(crate) fn start(conn: Arc<HttpConnection>) {
    let weak = Arc::downgrade(&conn);
    let handle = tokio::spawn(async move { push_loop(weak).await }).abort_handle();
    conn.push_abort.lock().unwrap().replace(handle);
}

/// 推送串流主迴圈。連線釋放（Web 無法升級）時結束。
async fn push_loop(weak: std::sync::Weak<HttpConnection>) {
    let mut last_event_id: Option<String> = None;
    let mut backoff: usize = 0;
    loop {
        let conn = match weak.upgrade() {
            Some(c) => c,
            None => return, // 連線已釋放
        };
        let session = conn.snapshot();
        let mut req = conn
            .with_headers(conn.client.get(&conn.url), "text/event-stream", &session);
        if let Some(id) = &last_event_id {
            req = req.header("Last-Event-ID", id);
        }
        let reconnect = match within_idle(None, req.send()).await {
            Ok(resp) => {
                let status = resp.status();
                let content_type = resp
                    .headers()
                    .get(CONTENT_TYPE)
                    .and_then(|v| v.to_str().ok())
                    .unwrap_or_default();
                if status.is_success() && media_type(content_type) == "text/event-stream" {
                    let got_content =
                        process_stream(&conn, resp, &mut last_event_id).await;
                    if got_content {
                        backoff = 0; // 收到任何內容，回到 1 秒
                    }
                    true // 串流結束：重連
                } else if status.is_client_error() {
                    match status.as_u16() {
                        // 408、429、帶 session 的 404：重連。
                        408 | 429 => true,
                        404 if session.id.is_some() => true,
                        // 405 與其他 4xx：停止，不再嘗試，只寫 debug log。
                        code => {
                            oh_my_moda_config::debug::log(
                                "mcp",
                                format!("MCP server '{}': push stream stopped with HTTP {code}", conn.server),
                            );
                            return;
                        }
                    }
                } else {
                    // 5xx 或其他失敗：重連。
                    true
                }
            }
            // 連線失敗：重連。
            Err(_) => true,
        };
        if !reconnect {
            return;
        }
        let secs = RECONNECT_INTERVALS[backoff.min(RECONNECT_INTERVALS.len() - 1)];
        backoff = (backoff + 1).min(RECONNECT_INTERVALS.len() - 1);
        tokio::time::sleep(Duration::from_secs(secs)).await;
    }
}

/// 讀取一組 SSE 串流，用 `handle_frame(None)` 處理每則訊息（`list_changed`
/// 會設定既有旗標）。傳回是否收到任何內容。
async fn process_stream(
    conn: &HttpConnection,
    mut resp: reqwest::Response,
    last_event_id: &mut Option<String>,
) -> bool {
    let mut parser = sse::Parser::default();
    let mut got_content = false;
    loop {
        match within_idle(None, resp.chunk()).await {
            Ok(Some(chunk)) => {
                got_content = true;
                let events = match parser.feed(&chunk) {
                    Ok(ev) => ev,
                    Err(e) => {
                        let msg =
                            format!("MCP server '{}': {e}; 推送串流停止。", conn.server);
                        oh_my_moda_config::debug::log("mcp", msg);
                        return got_content;
                    }
                };
                for event in events {
                    if let Some(id) = &event.id {
                        last_event_id.replace(id.clone());
                    }
                    let Ok(value) = serde_json::from_str::<Value>(&event.data) else { continue };
                    for frame in super::response::frames(value) {
                        let _: Option<Reply> =
                            conn.handle_frame(&frame, None, &conn.snapshot());
                    }
                }
            }
            Ok(None) | Err(_) => return got_content,
        }
    }
}
