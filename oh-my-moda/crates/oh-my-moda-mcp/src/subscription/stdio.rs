//! stdio 的 `events/stream` 推送訂閱（第 2 個 commit）。
//! 開訂閱 → 收內容 → 依結束原因處理，斷線後以 `disconnected` 停止。

use crate::connection::StdioConnection;
use crate::reader::StreamFrame;
use crate::subscription::state::{Signal, State};
use crate::subscription::EventUpdate;
use serde_json::Value;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::mpsc;

/// 推送訂閱迴圈：開訂閱、收內容、依結束原因處理，斷線後以 `disconnected` 停止。
/// 呼叫端丟棄 `Receiver` 時送 `notifications/cancelled` 並結束；頻道滿了或
/// 伺服器正常結束時照間隔重新訂閱（帶最後的位置）。
pub(crate) async fn stream_loop(
    conn: Arc<StdioConnection>,
    name: String,
    arguments: Value,
    mut tx: mpsc::Sender<EventUpdate>,
) {
    let mut state = State::new(name, arguments);
    let mut failures: usize = 0;
    loop {
        // 開訂閱（帶目前位置，state.cursor 已由先前的 notification 更新）。
        let (id, mut rx) = match conn.open_stream(state.params()).await {
            Ok(r) => r,
            Err(_) => {
                let _ = tx.send(EventUpdate::Stopped(format!(
                    "MCP server '{}' disconnected",
                    conn.server()
                ))).await;
                return;
            }
        };
        let mut clean_end = false;
        loop {
            match rx.recv().await {
                Some(StreamFrame::Notification(method, params)) => {
                    let kind = method.strip_prefix("notifications/events/").unwrap_or(&method);
                    match state.notification(kind, &params) {
                        Signal::Update(update) => {
                            let is_stopped = matches!(&update, EventUpdate::Stopped(_));
                            if tx.send(update).await.is_err() {
                                // 呼叫端丟棄 Receiver：送 cancelled 並結束。
                                conn.close_stream(id).await;
                                return;
                            }
                            if is_stopped {
                                return;
                            }
                        }
                        Signal::Nothing => {}
                        Signal::Error(value) => {
                            let msg = conn.rpc_error("events/stream", &value).to_string();
                            let _ = tx.send(EventUpdate::Stopped(msg)).await;
                            return;
                        }
                        Signal::Terminated(value) => {
                            let msg = conn.rpc_error("events/stream", &value).to_string();
                            let _ = tx.send(EventUpdate::Stopped(msg)).await;
                            return;
                        }
                    }
                }
                Some(StreamFrame::End(reply)) => {
                    match reply {
                        Ok(_) => {
                            clean_end = true; // 伺服器正常結束 → 重新訂閱
                            break;
                        }
                        Err(err) => {
                            let msg = conn.rpc_error("events/stream", &err).to_string();
                            let _ = tx.send(EventUpdate::Stopped(msg)).await;
                            return;
                        }
                    }
                }
                None => {
                    // channel 關閉（頻道滿了被移除）：照間隔重新訂閱。
                    break;
                }
            }
        }
        if !clean_end {
            // 頻道滿了被移除，不立即重訂閱，照間隔重試；失敗太多就結束。
            if failures >= crate::subscription::MAX_UNCONFIRMED {
                let _ = tx.send(EventUpdate::Stopped(format!(
                    "MCP server '{}' stopped the subscription",
                    conn.server()
                ))).await;
                return;
            }
        }
        let wait = crate::subscription::retry_delay(failures.min(crate::subscription::RETRY_SECS.len() - 1));
        failures += 1;
        if !wait_closed(&tx, wait).await {
            return;
        }
    }
}

/// 等待 `wait`；呼叫端先丟棄 `Receiver` 時立刻回 `false`。
async fn wait_closed(tx: &mpsc::Sender<EventUpdate>, wait: Duration) -> bool {
    tokio::select! {
        _ = tokio::time::sleep(wait) => true,
        _ = tx.closed() => false,
    }
}
