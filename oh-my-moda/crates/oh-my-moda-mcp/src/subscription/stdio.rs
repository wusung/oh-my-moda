//! stdio 的 `events/stream` 推送：開訂閱、收內容，結束後照間隔重新訂閱。

use super::state::{Signal, State};
use super::{retry_delay, EventUpdate, MAX_UNCONFIRMED};
use crate::connection::StdioConnection;
use crate::reader::StreamFrame;
use serde_json::Value;
use std::sync::Weak;
use std::time::Duration;
use tokio::sync::mpsc;
use tokio::time::Instant;

/// 一次訂閱維持這麼久，下次重新訂閱的間隔就從最短開始。
const STABLE: Duration = Duration::from_secs(30);

/// 一次訂閱如何結束。
enum End {
    /// 伺服器正常結束，或內容來不及讀而中斷：照間隔重新訂閱。
    Retry,
    /// 不再訂閱，文字是原因。
    Stop(String),
    /// 呼叫端已丟棄 `Receiver`。
    Dropped,
}

/// 訂閱到呼叫端丟棄 `Receiver`、連線釋放或訂閱結束為止。
/// 等待內容期間不持有連線，連線才能釋放。
pub(crate) async fn stream_loop(conn: Weak<StdioConnection>, name: String, arguments: Value, tx: mpsc::Sender<EventUpdate>) {
    let mut state = State::new(name, arguments);
    let mut attempt = 0;
    let mut unconfirmed = 0;
    loop {
        let started = Instant::now();
        let mut confirmed = false;
        match subscribe_once(&conn, &mut state, &tx, &mut confirmed).await {
            None | Some(End::Dropped) => return,
            Some(End::Stop(reason)) => {
                let _ = tx.send(EventUpdate::Stopped(reason)).await;
                return;
            }
            Some(End::Retry) => {}
        }
        unconfirmed = if confirmed { 0 } else { unconfirmed + 1 };
        if unconfirmed >= MAX_UNCONFIRMED {
            let reason = format!("the server ended the subscription {MAX_UNCONFIRMED} times without confirming it");
            let _ = tx.send(EventUpdate::Stopped(reason)).await;
            return;
        }
        if started.elapsed() >= STABLE {
            attempt = 0;
        }
        tokio::select! {
            _ = tokio::time::sleep(retry_delay(attempt)) => attempt += 1,
            _ = tx.closed() => return,
        }
    }
}

/// 開一次訂閱並處理到它結束。連線已釋放時為 `None`。
async fn subscribe_once(conn: &Weak<StdioConnection>, state: &mut State, tx: &mpsc::Sender<EventUpdate>, confirmed: &mut bool) -> Option<End> {
    let (id, mut frames) = {
        let conn = conn.upgrade()?;
        match conn.open_stream(state.params()).await {
            Ok(opened) => opened,
            Err(_) => return Some(End::Stop(disconnected(&conn))),
        }
    };
    loop {
        let frame = tokio::select! {
            frame = frames.recv() => frame,
            _ = tx.closed() => {
                conn.upgrade()?.close_stream(id).await;
                return Some(End::Dropped);
            }
        };
        let update = match frame {
            Some(StreamFrame::Notification(method, params)) => {
                let kind = method.strip_prefix("notifications/events/").unwrap_or(&method);
                *confirmed |= kind == "active";
                match state.notification(kind, &params) {
                    Signal::Nothing => continue,
                    Signal::Update(update) => update,
                    Signal::Error(error) => EventUpdate::Error(message(conn, &error)?),
                    Signal::Terminated(error) => return Some(End::Stop(message(conn, &error)?)),
                }
            }
            Some(StreamFrame::End(Ok(_))) => return Some(End::Retry),
            Some(StreamFrame::End(Err(error))) => return Some(End::Stop(message(conn, &error)?)),
            None => {
                let conn = conn.upgrade()?;
                if conn.at_eof() {
                    return Some(End::Stop(disconnected(&conn)));
                }
                conn.close_stream(id).await; // 內容來不及讀，登記已被移除：請伺服器停止這一次訂閱
                return Some(End::Retry);
            }
        };
        if tx.send(update).await.is_err() {
            conn.upgrade()?.close_stream(id).await;
            return Some(End::Dropped);
        }
    }
}

/// 伺服器錯誤的文字（已遮蔽設定中展開的值）。
fn message(conn: &Weak<StdioConnection>, error: &Value) -> Option<String> {
    Some(conn.upgrade()?.rpc_error("events/stream", error).to_string())
}

fn disconnected(conn: &StdioConnection) -> String {
    format!("MCP server '{}' disconnected", conn.server())
}
