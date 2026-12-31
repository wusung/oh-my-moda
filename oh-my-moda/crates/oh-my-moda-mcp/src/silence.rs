//! stdio 與 WebSocket 的閒置上限（REQ-406、SA-420 設計 §4.1）：`tools/call` 等待期間，
//! 連線超過上限沒有收到任何訊息就中止。HTTP 的版本在 `http/idle.rs`。

use crate::outcome::with_outcome;
use crate::reader::Pending;
use std::future::Future;
use std::time::Duration;
use tokio::time::Instant;

/// 伺服器設定的 `timeout` 比閒置上限長時，改用它（FR-319-09）。
pub(crate) fn limit_for(idle: Option<Duration>, tool_timeout: Option<Duration>) -> Option<Duration> {
    idle.map(|idle| match tool_timeout {
        Some(limit) if limit > idle => limit,
        _ => idle,
    })
}

/// 等待 `fut`；從開始等待與最後一次收到訊息兩者較晚的時間起算，超過 `idle` 回傳該上限，
/// `fut` 隨之丟棄。`None` 表示停用。
pub(crate) async fn within<T>(
    idle: Option<Duration>,
    pending: &std::sync::Mutex<Pending>,
    fut: impl Future<Output = T>,
) -> Result<T, Duration> {
    let Some(limit) = idle else { return Ok(fut.await) };
    let started = Instant::now();
    tokio::pin!(fut);
    loop {
        let heard = pending.lock().unwrap().last_received;
        // 上限大到算不出期限時視為沒有上限。
        let Some(deadline) = heard.map_or(started, |at| at.max(started)).checked_add(limit) else {
            return Ok(fut.await);
        };
        if Instant::now() >= deadline {
            return Err(limit);
        }
        tokio::select! {
            out = &mut fut => return Ok(out),
            _ = tokio::time::sleep_until(deadline) => {}
        }
    }
}

pub(crate) fn error(server: &str, method: &str, limit: Duration) -> anyhow::Error {
    anyhow::anyhow!(with_outcome(
        format!(
            "MCP server '{server}' sent no response or progress for {} ms while waiting for '{method}' (set CLAUDE_CODE_MCP_TOOL_IDLE_TIMEOUT to change the limit; 0 turns it off)",
            limit.as_millis()
        ),
        method
    ))
}

#[cfg(test)]
mod tests;
