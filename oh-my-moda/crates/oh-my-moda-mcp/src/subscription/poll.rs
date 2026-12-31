//! 輪詢傳輸：`events/poll` 反覆請求，依 `State` 處理每頁結果。

use crate::client::McpClient;
use crate::subscription::state::State;
use crate::subscription::EventUpdate;
use serde_json::Value;
use std::sync::Weak;
use std::time::{Duration, Instant};
use tokio::sync::mpsc;

/// 重試間隔（秒）；最後一個重複使用。
const RETRY_SECS: [u64; 6] = [1, 2, 4, 8, 16, 30];

/// 訂閱維持多久後，重試間隔重算為 1 秒。
const RETRY_RESET_AFTER: Duration = Duration::from_secs(30);

/// 連續幾次未得到確認就停止。
const MAX_UNCONFIRMED: usize = 5;

/// Abort codes for `events/poll`: server errors that end the subscription.
const POLL_STOP_CODES: [i64; 6] = [-32601, -32602, -32023, -32024, -32025, -32026];

/// 輪詢迴圈：反覆發送 `events/poll`，將結果透過 `tx` 送出。
/// `tx.closed()` 先完成就結束；送出 `Stopped` 後一定結束。
/// 背景工作只持有 `Weak<McpClient>`，`upgrade()` 失敗就直接結束。
pub(crate) async fn poll_loop(
    client: Weak<McpClient>,
    name: String,
    arguments: Value,
    mut tx: mpsc::Sender<EventUpdate>,
) {
    let mut state = State::new(name, arguments);
    let mut retry_index: usize = 0;
    let mut unconfirmed: usize = 0;
    let subscription_start = Instant::now();

    loop {
        // 呼叫端丟棄 Receiver → 結束。
        if tx.is_closed() {
            return;
        }
        // 連線已釋放 → 結束。
        let Some(client) = client.upgrade() else { return };

        // 連線已關閉。
        if client.is_closed() {
            let _ = tx.send(EventUpdate::Stopped(format!(
                "MCP server '{}' disconnected",
                client.name()
            ))).await;
            return;
        }

        // 30 秒以上才從 1 秒重算重試間隔。
        if subscription_start.elapsed() >= RETRY_RESET_AFTER {
            retry_index = 0;
        }

        let params = state.params();
        let timeout = client.timeouts().startup;
        let result = client.request_reply_raw("events/poll", params, timeout, "MCP_TIMEOUT").await;

        match result {
            // 傳輸層失敗：寫 debug log，照重試間隔再試。
            Err(err) => {
                oh_my_moda_config::debug::log(
                    "mcp",
                    format!("MCP server '{}' events/poll failed: {err:#}", client.name()),
                );
                unconfirmed += 1;
                if unconfirmed >= MAX_UNCONFIRMED {
                    let _ = tx.send(EventUpdate::Stopped(format!(
                        "MCP server '{}' events/poll failed: {err:#}",
                        client.name()
                    ))).await;
                    return;
                }
                if wait_retry(&mut tx, retry_index).await {
                    return;
                }
                retry_index = (retry_index + 1).min(RETRY_SECS.len() - 1);
                continue;
            }
            // 伺服器錯誤。
            Ok(Err((code, message))) => {
                if code.map_or(false, |c| POLL_STOP_CODES.contains(&c)) {
                    let _ = tx.send(EventUpdate::Stopped(format!(
                        "MCP server '{}' events/poll error: {message}",
                        client.name()
                    ))).await;
                    return;
                }
                // 其他錯誤：不通知呼叫端，寫 debug log，重試。
                oh_my_moda_config::debug::log(
                    "mcp",
                    format!(
                        "MCP server '{}' events/poll error (code {code:?}): {message}",
                        client.name()
                    ),
                );
                unconfirmed += 1;
                if unconfirmed >= MAX_UNCONFIRMED {
                    let _ = tx.send(EventUpdate::Stopped(format!(
                        "MCP server '{}' events/poll error (code {code:?}): {message}",
                        client.name()
                    ))).await;
                    return;
                }
                if wait_retry(&mut tx, retry_index).await {
                    return;
                }
                retry_index = (retry_index + 1).min(RETRY_SECS.len() - 1);
                continue;
            }
            // 伺服器回了結果：處理頁面。
            Ok(Ok(value)) => {
                unconfirmed = 0;
                let page = state.page(&value);
                for update in page.updates {
                    if tx.is_closed() {
                        return;
                    }
                    if tx.send(update.clone()).await.is_err() {
                        return;
                    }
                    if matches!(update, EventUpdate::Stopped(_)) {
                        return;
                    }
                }
                // 等待間隔，或呼叫端關閉。
                if page.wait == Duration::ZERO {
                    continue;
                }
                if wait_interval(&mut tx, page.wait).await {
                    return;
                }
            }
        }
    }
}

/// 等待重試間隔（帶抖動）；`tx.closed()` 先完成就回 `true`。
async fn wait_retry(tx: &mut mpsc::Sender<EventUpdate>, index: usize) -> bool {
    let secs = RETRY_SECS[index.min(RETRY_SECS.len() - 1)];
    let jitter = jitter_ms();
    let wait = Duration::from_secs(secs) + Duration::from_millis(jitter);
    wait_interval(tx, wait).await
}

/// 等待一段時間，同時監聽 `tx.closed()`。
async fn wait_interval(tx: &mut mpsc::Sender<EventUpdate>, wait: Duration) -> bool {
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
