//! 輪詢傳輸：反覆送出 `events/poll`，每頁結果由 [`State`] 處理。

use super::state::State;
use super::{retry_delay, EventUpdate, MAX_UNCONFIRMED};
use crate::client::McpClient;
use serde_json::Value;
use std::sync::Weak;
use std::time::Duration;
use tokio::sync::mpsc;

/// 伺服器回這些錯誤碼時結束訂閱，不重試。
const STOP_CODES: [i64; 6] = [-32601, -32602, -32023, -32024, -32025, -32026];

/// 一次輪詢的結果。
enum Reply {
    Page(Value),
    /// 暫時性失敗：不通知呼叫端，稍後再試。
    Retry(String),
    /// 訂閱已不可能成功。
    Stop(String),
}

/// 輪詢到呼叫端丟棄 `Receiver`、連線釋放或訂閱結束為止。
/// 只在送請求時持有連線；送出內容與等待期間都不持有，連線才能釋放。
pub(crate) async fn poll_loop(client: Weak<McpClient>, name: String, arguments: Value, tx: mpsc::Sender<EventUpdate>) {
    let mut state = State::new(name, arguments);
    let mut failures = 0;
    loop {
        let reply = tokio::select! {
            reply = request(&client, state.params()) => reply,
            _ = tx.closed() => return,
        };
        let (updates, wait) = match reply {
            None => return,
            Some(Reply::Page(result)) => {
                failures = 0;
                let page = state.page(&result);
                (page.updates, page.wait)
            }
            Some(Reply::Retry(reason)) if failures + 1 < MAX_UNCONFIRMED => {
                oh_my_moda_config::debug::log("mcp", format!("events/poll will be retried: {reason}"));
                failures += 1;
                (Vec::new(), retry_delay(failures - 1))
            }
            Some(Reply::Retry(reason) | Reply::Stop(reason)) => {
                let _ = tx.send(EventUpdate::Stopped(reason)).await;
                return;
            }
        };
        for update in updates {
            if tx.send(update).await.is_err() {
                return;
            }
        }
        if !pause(&tx, wait).await {
            return;
        }
    }
}

/// 送出一次 `events/poll`。連線已釋放時為 `None`。
async fn request(client: &Weak<McpClient>, params: Value) -> Option<Reply> {
    let client = client.upgrade()?;
    if client.is_closed() {
        return Some(Reply::Stop(format!("MCP server '{}' disconnected", client.name())));
    }
    let limit = client.timeouts().startup;
    Some(match client.request_reply_raw("events/poll", params, limit, "MCP_TIMEOUT").await {
        Ok(Ok(result)) => Reply::Page(result),
        Ok(Err(e)) if e.unauthorized || e.code.is_some_and(|code| STOP_CODES.contains(&code)) => Reply::Stop(e.message),
        Ok(Err(e)) => Reply::Retry(e.message),
        Err(e) => Reply::Retry(format!("{e:#}")),
    })
}

/// 等待 `wait`；呼叫端先丟棄 `Receiver` 時立刻回 `false`。
async fn pause(tx: &mpsc::Sender<EventUpdate>, wait: Duration) -> bool {
    tokio::select! {
        _ = tokio::time::sleep(wait) => true,
        _ = tx.closed() => false,
    }
}
