use crate::client::McpClient;
use crate::events::McpEventSink;
use crate::timeouts::McpTimeouts;
use anyhow::{anyhow, Result};
use oh_my_moda_config::mcp::McpConfig;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;

/// Per-server slot: `None` until the handshake succeeds.
type Slot = Arc<Mutex<Option<Arc<McpClient>>>>;

/// Session-scoped set of MCP clients.
///
/// Each server is spawned lazily on first use and at most once per session:
/// a server whose process exited stays cached and keeps reporting that it is
/// not running (no silent respawn). A failed handshake is not cached, so the
/// next call tries again. Different servers connect concurrently (each has
/// its own slot; SA-305 NFR-287-02). [`McpClientPool::shutdown`] stops every
/// server (close stdin → grace → kill → reap); children are also killed when
/// the pool is dropped, and on `std::process::exit`／SIGINT／SIGTERM／SIGHUP
/// via the process-wide child registry.
pub struct McpClientPool {
    config: McpConfig,
    timeouts: McpTimeouts,
    slots: Mutex<HashMap<String, Slot>>,
    /// Receives server-pushed events; `None` = event subscriptions off.
    sink: Option<McpEventSink>,
}

impl McpClientPool {
    pub fn new(config: McpConfig, timeouts: McpTimeouts) -> Self {
        oh_my_moda_config::debug::log_with("mcp", || {
            format!("MCP pool created: {} configured server(s) [{}]", config.len(), config.server_names().join(", "))
        });
        Self { config, timeouts, slots: Mutex::new(HashMap::new()), sink: None }
    }

    /// Enable (`Some`) or disable (`None`) MCP event subscriptions for every
    /// server this pool starts (SA-267, opt-in; default off).
    pub fn with_event_sink(mut self, sink: Option<McpEventSink>) -> Self {
        self.sink = sink;
        self
    }

    pub fn timeouts(&self) -> McpTimeouts {
        self.timeouts
    }

    /// The `--mcp-config` servers this pool may start.
    pub fn config(&self) -> &McpConfig {
        &self.config
    }

    /// Shut down every server started by this pool (concurrently). The
    /// clients stay cached, so later calls report them as not running
    /// instead of respawning.
    pub async fn shutdown(&self) {
        let slots: Vec<Slot> = self.slots.lock().await.values().cloned().collect();
        let mut tasks = Vec::new();
        for slot in slots {
            if let Some(client) = slot.lock().await.clone() {
                tasks.push(tokio::spawn(async move { client.shutdown().await }));
            }
        }
        for task in tasks {
            let _ = task.await;
        }
    }

    /// Return the connected client for `name`, starting it if needed.
    pub async fn client(&self, name: &str) -> Result<Arc<McpClient>> {
        let entry = self
            .config
            .get(name)
            .ok_or_else(|| anyhow!("MCP server '{}' is not configured in --mcp-config", name))?;
        let slot = self.slots.lock().await.entry(name.to_string()).or_default().clone();
        let mut slot = slot.lock().await;
        if let Some(client) = slot.as_ref() {
            return Ok(client.clone());
        }
        oh_my_moda_config::debug::log("mcp", format!("starting MCP server {name:?}"));
        let client = match McpClient::connect(name, entry, self.timeouts, self.sink.clone()).await {
            Ok(c) => Arc::new(c),
            Err(e) => {
                oh_my_moda_config::debug::log("mcp", format!("MCP server {name:?} failed to start: {e:#}"));
                return Err(e);
            }
        };
        oh_my_moda_config::debug::log("mcp", format!("MCP server {name:?} connected"));
        *slot = Some(client.clone());
        Ok(client)
    }
}
