//! 輪詢傳輸：`events/poll` 反覆請求，依 `State` 處理每頁結果。

use crate::client::McpClient;
use crate::subscription::state::State;
use crate::subscription::EventUpdate;
use crate::transport::ReplyError;
use anyhow::Result;
use serde_json::Value;
use std::sync::Weak;
use tokio::sync::mpsc;

/// 輪詢迴圈：反覆發送 `events/poll`，將結果透過 `tx` 送出。
/// `tx.closed()` 先完成就結束；送出 `Stopped` 後一定結束。
/// 背景工作只持有 `Weak<McpClient>`：請求函式 `upgrade()`、送請求、取得結果
/// 與伺服器名稱後 `Arc` 立即丟棄，之後的 `tx.send` 與等待都不持有 `Arc`。
pub(crate) async fn poll_loop(
    client: Weak<McpClient>,
    name: String,
    arguments: Value,
    mut tx: mpsc::Sender<EventUpdate>,
) {
    let mut state = State::new(name, arguments);
    let mut retry_index: usize = 0;
    let mut unconfirmed: usize = 0;

    loop {
        // 呼叫端丟棄 Receiver → 結束。
        if tx.is_closed() {
            return;
        }

        // 僅在送請求時短暫持有 Arc。
        let (server_name, result) = match client.upgrade() {
            Some(client) => {
                let timeout = client.timeouts().startup;
                let result = client
                    .request_reply_raw("events/poll", state.params(), timeout, "MCP_TIMEOUT")
                    .await;
                (client.name().to_string(), result)
            }
            None => return,
        };

        match handle_result(
            &mut state,
            &server_name,
            &mut retry_index,
            &mut unconfirmed,
            result,
        ) {
            PollAction::Send(updates) => {
                for update in updates {
                    if tx.is_closed() {
                        return;
                    }
                    let is_stopped = matches!(&update, EventUpdate::Stopped(_));
                    if tx.send(update).await.is_err() {
                        return;
                    }
                    if is_stopped {
                        return;
                    }
                }
            }
            PollAction::Continue => continue,
            PollAction::Stop => return,
            PollAction::Wait { wait } => {
                if wait_interval(&mut tx, wait).await {
                    return;
                }
            }
        }
    }
}

/// 處理一個 `events/poll` 結果後的動作。
enum PollAction {
    /// 送出一組 `EventUpdate` 給呼叫端。
    Send(Vec<EventUpdate>),
    /// 繼續下一輪。
    Continue,
    /// 停止訂閱。
    Stop,
    /// 等待一段時間（可能因 `tx.closed()` 提前結束）。
    Wait { wait: std::time::Duration },
}

/// 處理傳輸層失敗：寫 debug log，照重試間隔再試。
fn handle_transport_error(
    server_name: &str,
    err: &anyhow::Error,
    unconfirmed: &mut usize,
    retry_index: &mut usize,
) -> PollAction {
    oh_my_moda_config::debug::log(
        "mcp",
        format!("MCP server '{server_name}' events/poll failed: {err:#}"),
    );
    *unconfirmed += 1;
    if *unconfirmed >= crate::subscription::MAX_UNCONFIRMED {
        return PollAction::Send(vec![EventUpdate::Stopped(format!(
            "MCP server '{server_name}' events/poll failed: {err:#}"
        ))]);
    }
    let secs = crate::subscription::RETRY_SECS[(*retry_index).min(crate::subscription::RETRY_SECS.len() - 1)];
    *retry_index = (*retry_index + 1).min(crate::subscription::RETRY_SECS.len() - 1);
    let wait = std::time::Duration::from_secs(secs) + std::time::Duration::from_millis(jitter_ms());
    PollAction::Wait { wait }
}

/// 處理伺服器錯誤：unauthorized 或 POLL_STOP_CODES → Stopped；其他 → 重試。
fn handle_server_error(
    server_name: &str,
    err: &ReplyError,
    unconfirmed: &mut usize,
    retry_index: &mut usize,
) -> PollAction {
    if err.unauthorized
        || err.code.map_or(false, |c| crate::subscription::POLL_STOP_CODES.contains(&c))
    {
        return PollAction::Send(vec![EventUpdate::Stopped(err.message.clone())]);
    }
    oh_my_moda_config::debug::log(
        "mcp",
        format!(
            "MCP server '{server_name}' events/poll error (code {:?}): {}",
            err.code, err.message
        ),
    );
    *unconfirmed += 1;
    if *unconfirmed >= crate::subscription::MAX_UNCONFIRMED {
        return PollAction::Send(vec![EventUpdate::Stopped(format!(
            "MCP server '{server_name}' events/poll error: {}",
            err.message
        ))]);
    }
    let secs = crate::subscription::RETRY_SECS[(*retry_index).min(crate::subscription::RETRY_SECS.len() - 1)];
    *retry_index = (*retry_index + 1).min(crate::subscription::RETRY_SECS.len() - 1);
    let wait = std::time::Duration::from_secs(secs) + std::time::Duration::from_millis(jitter_ms());
    PollAction::Wait { wait }
}

/// 處理伺服器結果：成功則處理頁面並重置重試狀態。
fn handle_server_result(
    state: &mut State,
    value: Value,
    retry_index: &mut usize,
    unconfirmed: &mut usize,
) -> PollAction {
    *retry_index = 0;
    *unconfirmed = 0;
    let page = state.page(&value);
    if !page.updates.is_empty() {
        return PollAction::Send(page.updates);
    }
    let wait = page.wait;
    if wait == std::time::Duration::ZERO {
        return PollAction::Continue;
    }
    PollAction::Wait { wait }
}

/// 處理一個 `events/poll` 結果。
fn handle_result(
    state: &mut State,
    server_name: &str,
    retry_index: &mut usize,
    unconfirmed: &mut usize,
    result: Result<Result<Value, ReplyError>>,
) -> PollAction {
    match result {
        Err(err) => handle_transport_error(server_name, &err, unconfirmed, retry_index),
        Ok(Err(err)) => handle_server_error(server_name, &err, unconfirmed, retry_index),
        Ok(Ok(value)) => handle_server_result(state, value, retry_index, unconfirmed),
    }
}

/// 等待重試間隔（帶抖動）；`tx.closed()` 先完成就回 `true`。
async fn wait_retry(tx: &mut mpsc::Sender<EventUpdate>, index: usize) -> bool {
    let secs = crate::subscription::RETRY_SECS[index.min(crate::subscription::RETRY_SECS.len() - 1)];
    let jitter = jitter_ms();
    let wait = std::time::Duration::from_secs(secs) + std::time::Duration::from_millis(jitter);
    wait_interval(tx, wait).await
}

/// 等待一段時間，同時監聽 `tx.closed()`。
async fn wait_interval(tx: &mut mpsc::Sender<EventUpdate>, wait: std::time::Duration) -> bool {
    tokio::select! {
        _ = tokio::time::sleep(wait) => false,
        _ = tx.closed() => true,
    }
}

/// 0～500 毫秒的抖動，以系統時間的奈秒取餘數。
fn jitter_ms() -> u64 {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.subsec_nanos())
        .unwrap_or(0);
    (nanos % 500u32) as u64
}
