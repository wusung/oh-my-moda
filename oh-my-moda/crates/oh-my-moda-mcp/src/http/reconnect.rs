//! 會話中斷線的背景重連（REQ-319 FR-319-23）。
//! POST 或推送串流的連線被拒時，在背景最多重做 5 次 `initialize`；都失敗後，由下一次呼叫再試一次。

use super::HttpConnection;
use crate::server_error::McpServerError;
use anyhow::{anyhow, bail, Result};
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex, OnceLock, Weak};
use std::time::Duration;
use tokio::sync::watch;
use tokio::task::AbortHandle;

/// 各次重連前的等待；長度就是重連次數。
pub type ReconnectDelays = [Duration; 5];

pub(crate) const RECONNECT_DELAYS: ReconnectDelays = [
    Duration::from_secs(1),
    Duration::from_secs(2),
    Duration::from_secs(4),
    Duration::from_secs(8),
    Duration::from_secs(16),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum LinkState {
    Connected,
    /// 背景重連中；期間的呼叫照常直接送出。
    Reconnecting,
    /// 背景重連已放棄；下一次呼叫先恢復連線。
    Failed,
}

/// 連線狀態。每個連線只有一份，推送串流以 [`Link::subscribe`] 等待恢復。
pub(super) struct Link {
    state: watch::Sender<LinkState>,
    /// 重連工作持有的 `Weak` 與等待時間；沒有啟動背景工作的連線（健康檢查）是空的，不會重連。
    owner: OnceLock<(Weak<HttpConnection>, ReconnectDelays)>,
    task: Mutex<Option<AbortHandle>>,
}

impl Default for Link {
    fn default() -> Self {
        Self { state: watch::Sender::new(LinkState::Connected), owner: OnceLock::new(), task: Mutex::default() }
    }
}

impl Link {
    pub(super) fn subscribe(&self) -> watch::Receiver<LinkState> {
        self.state.subscribe()
    }

    fn get(&self) -> LinkState {
        *self.state.borrow()
    }

    /// 從 `from` 之一改為 `to`；狀態不符時不改並回傳 false。
    fn change(&self, from: &[LinkState], to: LinkState) -> bool {
        self.state.send_if_modified(|state| {
            let matched = from.contains(state);
            if matched {
                *state = to;
            }
            matched
        })
    }

    /// 中止重連工作（shutdown 與 Drop）。
    pub(super) fn abort(&self) {
        if let Some(task) = self.task.lock().unwrap().take() {
            task.abort();
        }
    }
}

impl HttpConnection {
    /// 允許這個連線在斷線後重連；由 `McpClient::start_background` 呼叫。
    pub(crate) fn watch_link(self: &Arc<Self>, delays: ReconnectDelays) {
        let _ = self.link.owner.set((Arc::downgrade(self), delays));
    }

    /// 連線被拒：目前是已連線時啟動重連工作，不等待。同一時間只有一個。
    pub(super) fn connection_refused(&self) {
        let Some((weak, delays)) = self.link.owner.get() else { return };
        if self.is_closed() || !self.link.change(&[LinkState::Connected], LinkState::Reconnecting) {
            return;
        }
        self.log_link("disconnected, reconnecting in the background");
        let task = tokio::spawn(reconnect(weak.clone(), *delays));
        *self.link.task.lock().unwrap() = Some(task.abort_handle());
    }

    /// `initialize` 已成功。原本是斷線時，重啟後的工具可能不同，所以標記需要重新探索。
    pub(super) fn link_restored(&self) {
        if self.link.change(&[LinkState::Reconnecting, LinkState::Failed], LinkState::Connected) {
            self.notifications.tools_changed.store(true, Ordering::SeqCst);
            self.log_link("reconnected");
        }
    }

    /// 重連已放棄。
    pub(super) fn is_down(&self) -> bool {
        self.link.get() == LinkState::Failed
    }

    /// 重連已放棄時，在送出呼叫前試一次；失敗時維持放棄，不再啟動背景重連。
    pub(super) async fn restore_if_failed(&self) -> Result<()> {
        if self.link.get() != LinkState::Failed {
            return Ok(());
        }
        self.restore().await.map_err(|e| {
            // 401／403 保留型別，錯誤本身已說明如何處理。
            if is_unauthorized(&e) {
                return e;
            }
            anyhow!("MCP server '{}' is disconnected, and reconnecting failed (the next call will try again): {e:#}", self.server)
        })
    }

    /// 重做一次 `initialize`。等到鎖時若已由別人恢復，直接成功。
    async fn restore(&self) -> Result<()> {
        let _guard = self.reinit.lock().await;
        if self.link.get() == LinkState::Connected {
            return Ok(());
        }
        match tokio::time::timeout(self.startup, self.handshake()).await {
            Ok(result) => result?,
            Err(_) => bail!("timed out after {} ms waiting for 'initialize'", self.startup.as_millis()),
        };
        self.link_restored();
        Ok(())
    }

    fn log_link(&self, message: &str) {
        oh_my_moda_config::debug::log("mcp", format!("MCP server '{}': {message}", self.server));
    }
}

/// 等待期間只持有 `Weak`；只有 `initialize` 進行中持有 `Arc`，最長為 MCP_TIMEOUT。
async fn reconnect(weak: Weak<HttpConnection>, delays: ReconnectDelays) {
    for delay in delays {
        tokio::time::sleep(delay).await;
        let Some(conn) = weak.upgrade() else { return };
        match conn.restore().await {
            Ok(()) => return,
            Err(e) if is_unauthorized(&e) => break,
            Err(_) => {}
        }
    }
    let Some(conn) = weak.upgrade() else { return };
    if conn.link.change(&[LinkState::Reconnecting], LinkState::Failed) {
        conn.log_link("could not reconnect; the next call will try again");
    }
}

fn is_unauthorized(error: &anyhow::Error) -> bool {
    matches!(error.downcast_ref::<McpServerError>(), Some(McpServerError::Unauthorized { .. }))
}

#[cfg(test)]
mod tests;
