use crate::client::McpClient;
use crate::era::EraCache;
use crate::retry;
use crate::events::McpEventSink;
use crate::http::{ReconnectDelays, RECONNECT_DELAYS};
use crate::timeouts::McpTimeouts;
use anyhow::{anyhow, Result};
use oh_my_moda_config::mcp::McpConfig;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;

type Slot = Arc<Mutex<Option<Arc<McpClient>>>>;

/// Session-scoped set of MCP clients.
///
/// Each server is spawned lazily on first use and at most once per session:
/// a server whose process exited stays cached and keeps reporting that it is
/// not running (no silent respawn). A failed handshake is not cached, so the
/// next call tries again. [`McpClientPool::shutdown`] stops every server
/// (close stdin → grace → kill → reap); children are also killed when the
/// pool is dropped, and on `std::process::exit`／SIGINT／SIGTERM／SIGHUP via
/// the process-wide child registry.
pub struct McpClientPool {
    config: McpConfig,
    timeouts: McpTimeouts,
    /// One slot per server; its lock is held while that server starts, so
    /// different servers start in parallel and each at most once.
    clients: Mutex<HashMap<String, Slot>>,
    /// Receives server-pushed events; `None` = event subscriptions off.
    sink: Option<McpEventSink>,
    /// 會話中斷線後各次重連前的等待（FR-319-23）。
    reconnect_delays: ReconnectDelays,
    /// stdio 新舊版判斷結果快取（記憶體，不寫檔；AC-D307-07）。
    era_cache: Arc<EraCache>,
}

impl McpClientPool {
    pub fn new(config: McpConfig, timeouts: McpTimeouts) -> Self {
        oh_my_moda_config::debug::log_with("mcp", || {
            format!("MCP pool created: {} configured server(s) [{}]", config.len(), config.server_names().join(", "))
        });
        for (name, server) in &config.servers {
            server.expanded().log_notes(name, server.origin());
        }
        Self { config, timeouts, clients: Mutex::new(HashMap::new()), sink: None, reconnect_delays: RECONNECT_DELAYS, era_cache: Arc::new(EraCache::new()) }
    }

    /// Enable (`Some`) or disable (`None`) MCP event subscriptions for every
    /// server this pool starts (SA-267, opt-in; default off).
    pub fn with_event_sink(mut self, sink: Option<McpEventSink>) -> Self {
        self.sink = sink;
        self
    }

    /// 測試用：縮短會話中斷線後的重連等待。
    #[doc(hidden)]
    pub fn with_reconnect_delays(mut self, delays: ReconnectDelays) -> Self {
        self.reconnect_delays = delays;
        self
    }

    pub fn timeouts(&self) -> McpTimeouts {
        self.timeouts
    }

    /// Shut down every server started by this pool (concurrently). The
    /// clients stay cached, so later calls report them as not running
    /// instead of respawning.
    pub async fn shutdown(&self) {
        let slots: Vec<Slot> = self.clients.lock().await.values().cloned().collect();
        let mut tasks = Vec::new();
        for slot in slots {
            tasks.push(tokio::spawn(async move {
                if let Some(client) = slot.lock().await.as_ref() {
                    client.shutdown().await;
                }
            }));
        }
        for task in tasks {
            let _ = task.await;
        }
    }

    /// Return the connected client for `name`, starting it if needed.
    pub async fn client(&self, name: &str) -> Result<Arc<McpClient>> {
        let server = self
            .config
            .server(name)
            .ok_or_else(|| anyhow!("MCP server '{}' is not configured in --mcp-config", name))?;
        let slot = self.clients.lock().await.entry(name.to_string()).or_default().clone();
        let mut slot = slot.lock().await;
        if let Some(client) = slot.as_ref() {
            return Ok(client.clone());
        }
        oh_my_moda_config::debug::log("mcp", format!("starting MCP server {name:?}"));
        // 暫時性失敗（連線被拒、逾時、5xx、429）最多重試 3 次（FR-319-19）；每次嘗試各自受 MCP_TIMEOUT 限制。
        let (timeouts, sink) = (self.timeouts, self.sink.clone());
        let attempt = move || McpClient::attempt(name, server, timeouts, sink.clone(), &self.era_cache);
        let client = match retry::run(&format!("MCP server {name:?} connect"), retry::Policy::Startup, attempt).await {
            Ok(c) => Arc::new(c),
            Err(e) => {
                oh_my_moda_config::debug::log("mcp", format!("MCP server {name:?} failed to start: {e:#}"));
                return Err(e);
            }
        };
        oh_my_moda_config::debug::log("mcp", format!("MCP server {name:?} connected"));
        *slot = Some(client.clone());
        // 連線成功後啟動推送串流（FR-319-21）；connect（健康檢查）不開 GET。
        client.start_background(self.reconnect_delays);
        Ok(client)
    }
}
