//! SA-305：session 的 MCP 工具來源（REQ-287）。
//!
//! 第一次送模型請求前（[`super::sync_tools`]）平行連上每個 `--mcp-config` server、
//! 取完 `tools/list`，之後只在 server 送 `notifications/tools/list_changed` 時重取該
//! server（失敗保留先前清單，FR-287-11）。失敗的 server 不註冊工具並在 stderr 說明。

use super::{discover, report};
use crate::tool::Tool;
use anyhow::{anyhow, Result};
use oh_my_moda_config::mcp::{McpConfig, McpServerEntry};
use oh_my_moda_config::settings::Settings;
use oh_my_moda_mcp::{McpClientPool, McpTimeouts};
use serde_json::Value;
use std::collections::BTreeMap;
use std::sync::Arc;
use tokio::sync::Mutex;

/// Shared by every MCP adapter of a session.
pub struct McpHub {
    /// Settings with tool rules applied (deny rules hide tools).
    pub(crate) settings: Arc<Settings>,
    /// Session-scoped MCP clients (one spawn per server).
    pub(crate) pool: McpClientPool,
    /// Whether `--strict-mcp-config` was passed (REQ-052 wording).
    strict: bool,
    /// Whether `--restricted` was passed (per-server `allowed_commands`).
    restricted: bool,
    state: Mutex<State>,
}

#[derive(Default)]
struct State {
    discovered: bool,
    /// Last good `tools/list` per connected server (config order).
    listings: BTreeMap<String, Vec<Value>>,
    /// Tool-name limit the current set was built for.
    limit: usize,
    /// `mcp__*` adapters built for `limit` (they hold the hub weakly).
    current: Vec<Arc<dyn Tool>>,
}

impl McpHub {
    /// Hub with `MCP_TIMEOUT`／`MCP_TOOL_TIMEOUT` from the environment.
    pub fn new(settings: Arc<Settings>, config: McpConfig, strict: bool, restricted: bool) -> Arc<Self> {
        Self::with_timeouts(settings, config, strict, restricted, McpTimeouts::from_env())
    }

    /// Hub with explicit MCP timeouts.
    pub fn with_timeouts(
        settings: Arc<Settings>,
        config: McpConfig,
        strict: bool,
        restricted: bool,
        timeouts: McpTimeouts,
    ) -> Arc<Self> {
        let pool = McpClientPool::new(config, timeouts).with_event_sink(crate::tool::mcp_events::session_sink());
        Arc::new(Self { settings, pool, strict, restricted, state: Mutex::default() })
    }

    /// Tools to offer the model now: discovers on first use, refreshes servers
    /// that announced `list_changed`, and rebuilds when `limit` changes.
    pub async fn tools(self: &Arc<Self>, limit: usize) -> Vec<Arc<dyn Tool>> {
        let mut state = self.state.lock().await;
        let mut changed = !state.discovered || state.limit != limit;
        if !state.discovered {
            state.discovered = true;
            for (server, outcome) in discover::connect_all(&self.pool).await {
                match outcome {
                    Ok(list) => {
                        state.listings.insert(server, list);
                    }
                    Err(e) => report::server_failed(&server, self.pool.config().get(&server), &e),
                }
            }
        }
        let servers: Vec<String> = state.listings.keys().cloned().collect();
        for server in servers {
            let Ok(client) = self.pool.client(&server).await else { continue };
            if !client.take_tools_changed() {
                continue;
            }
            match client.list_all_tools().await {
                Ok(list) => {
                    state.listings.insert(server, list);
                    changed = true;
                }
                Err(e) => report::refresh_failed(&server, &e),
            }
        }
        if changed {
            state.limit = limit;
            state.current = discover::build(self, &state.listings, limit);
        }
        let mut tools = state.current.clone();
        tools.extend(discover::resource_tools(self, !state.listings.is_empty()));
        tools
    }

    /// Servers whose `tools/list` succeeded (config order).
    pub async fn connected_servers(&self) -> Vec<String> {
        self.state.lock().await.listings.keys().cloned().collect()
    }

    /// Enforce the `--mcp-config` allow-list (REQ-052 wording).
    pub(crate) fn check_server(&self, name: &str) -> Result<&McpServerEntry> {
        if let Some(entry) = self.pool.config().get(name) {
            return Ok(entry);
        }
        if self.strict {
            Err(anyhow!(
                "strict-mcp-config: MCP server '{}' is not allowed: it is not listed in --mcp-config \
                 (strict mode permits only servers explicitly present in --mcp-config)",
                name
            ))
        } else {
            Err(anyhow!("MCP server '{}' is not configured; pass --mcp-config <file> listing it to enable it", name))
        }
    }

    /// `--restricted`: a server with `allowed_commands` only runs those tools.
    pub(crate) fn check_restricted(&self, server: &str, tool: &str) -> Result<()> {
        let entry = self.check_server(server)?;
        if self.restricted && !entry.allowed_commands.is_empty() && !entry.allowed_commands.iter().any(|c| c == tool) {
            Err(anyhow!("Command not allowed in restricted mode"))
        } else {
            Ok(())
        }
    }
}
