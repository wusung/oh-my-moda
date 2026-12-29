//! HTTP 連線被拒時的背景重連（REQ-319 FR-319-23）。
//! 狀態 Connected／Reconnecting/Failed 放在獨立的 Arc（含 Notify），讓背景工作
//! 不必持連線就能等待；連線本身在等待網路或計時期間只持 Weak。

use super::HttpConnection;
use crate::timeouts::DEFAULT_STARTUP_MS;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{Mutex, Notify};

/// 重連等待（秒）：1、2、4、8、16，第 5 次失敗後宣告 Failed。
const RECONNECT_SECS: &[u64] = &[1, 2, 4, 8, 16];
/// 最多重連次數，超過則進入 Failed。
const MAX_ATTEMPTS: usize = 5;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SessionState {
    Connected,
    Reconnecting,
    Failed,
}

struct Inner {
    state: Mutex<SessionState>,
    notify: Notify,
    /// 同一時間只允許一個重連工作。
    reconnecting: Mutex<bool>,
}

/// 會話連線狀態：獨立於 HttpConnection 的 Arc。
pub(crate) struct Reconnect {
    inner: Arc<Inner>,
}

impl Reconnect {
    pub(crate) fn new() -> Self {
        Self {
            inner: Arc::new(Inner {
                state: Mutex::new(SessionState::Connected),
                notify: Notify::new(),
                reconnecting: Mutex::new(false),
            }),
        }
    }

    /// 目前狀態（非同步，因為用 tokio::sync::Mutex 確保可跨執行緒傳送）。
    pub(crate) async fn state(&self) -> SessionState {
        *self.inner.state.lock().await
    }

    /// 偵測到連線被拒（Cause::Connect）時呼叫：啟動最多一個背景重連工作。
    /// 呼叫端不等待；重連由背景執行緒進行，期間只在 handshake 時短暫持連線。
    pub(crate) async fn note_connect_failed(&self, weak: std::sync::Weak<HttpConnection>) {
        let mut started = self.inner.reconnecting.lock().await;
        if *started {
            return;
        }
        *started = true;
        drop(started);
        *self.inner.state.lock().await = SessionState::Reconnecting;
        self.inner.notify.notify_waiters();

        let state = self.inner.clone();
        tokio::spawn(async move {
            let mut attempts: usize = 0;
            loop {
                let secs = RECONNECT_SECS[attempts.min(RECONNECT_SECS.len() - 1)];
                tokio::time::sleep(Duration::from_secs(secs)).await;
                let timeout = Duration::from_millis(DEFAULT_STARTUP_MS);
                let conn = match weak.upgrade() {
                    Some(c) => c,
                    None => {
                        // 連線已釋放，重連工作結束。
                        *state.state.lock().await = SessionState::Failed;
                        state.notify.notify_waiters();
                        *state.reconnecting.lock().await = false;
                        return;
                    }
                };
                let result = tokio::time::timeout(timeout, conn.handshake()).await;
                match result {
                    Ok(Ok(())) => {
                        // 重啟後的工具可能不同，標示需要重新探索。
                        conn.notifications.tools_changed.store(true, Ordering::SeqCst);
                        *state.state.lock().await = SessionState::Connected;
                        state.notify.notify_waiters();
                        *state.reconnecting.lock().await = false;
                        return;
                    }
                    // 401／403 與其他失敗都計入；5 次後進入 Failed。
                    _ => {}
                }
                attempts += 1;
                if attempts >= MAX_ATTEMPTS {
                    *state.state.lock().await = SessionState::Failed;
                    state.notify.notify_waiters();
                    *state.reconnecting.lock().await = false;
                    return;
                }
            }
        });
    }

    /// 手動標記為 Connected（由 Failed 狀態的下一次成功 handshake 呼叫）。
    pub(crate) async fn set_connected(&self) {
        *self.inner.state.lock().await = SessionState::Connected;
        self.inner.notify.notify_waiters();
    }

    /// 推送串流：狀態不是 Connected 時暫停，等到恢復。
    pub(crate) async fn wait_connected(&self) {
        loop {
            match self.state().await {
                SessionState::Connected => return,
                _ => self.inner.notify.notified().await,
            }
        }
    }
}

impl Default for Reconnect {
    fn default() -> Self {
        Self::new()
    }
}
