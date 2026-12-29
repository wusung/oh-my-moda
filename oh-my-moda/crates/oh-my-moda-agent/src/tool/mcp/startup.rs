//! Starting the session's servers in the background (REQ-319 FR-319-18).
//!
//! Each configured server gets its own task (connect, then `tools/list`). The
//! caller decides how long to wait for them:
//! - [`StartMode::Background`] (interactive): do not wait at all.
//! - [`StartMode::Foreground`] (`-p`, plugin commands): wait per server until it
//!   answers, or until its deadline. Servers from `--mcp-config` and the server
//!   of `--permission-prompt-tool` get `MCP_TIMEOUT`; other servers get 2 seconds.
//!   Both limits count from the start. A server that misses its deadline keeps
//!   connecting in the background.

use super::catalog::report;
use super::McpSession;
use futures::future::join_all;
use oh_my_moda_config::mcp::McpServer;
use oh_my_moda_config::mcp_names::split_configured;
use std::time::Duration;
use tokio::sync::watch;
use tokio::time::Instant;

/// How long a non-`--mcp-config` server may hold up a foreground command.
const OTHER_SERVER_WAIT: Duration = Duration::from_secs(2);

/// When the caller waits for the session's servers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StartMode {
    /// Interactive sessions: never wait; tools and instructions arrive from the next model request.
    Background,
    /// `-p` and plugin commands. `permission_tool` is the `--permission-prompt-tool` value, if any.
    Foreground { permission_tool: Option<String> },
}

impl McpSession {
    /// Start one background task per configured server. Returns one receiver per
    /// server; its value becomes `true` when the server's task has finished.
    pub(super) fn start_all(&self) -> Vec<(String, watch::Receiver<bool>)> {
        let mut tasks = self.tasks.lock().unwrap();
        self.config
            .server_names()
            .into_iter()
            .map(|name| {
                let (done, receiver) = watch::channel(false);
                let (pool, catalog, owned) = (self.pool.clone(), self.catalog.clone(), name.to_string());
                tasks.push(tokio::spawn(async move {
                    Self::connect_one(&pool, &catalog, &owned).await;
                    let _ = done.send(true);
                }));
                (name.to_string(), receiver)
            })
            .collect()
    }

    /// Start every server and wait until all have finished (no deadline).
    pub async fn discover(&self) {
        let started = self.start_all();
        join_all(started.into_iter().map(|(_, done)| wait_done(done, None))).await;
    }

    /// Start every server and wait for each one up to its deadline (see the module docs).
    pub(super) async fn start_and_wait(&self, permission_tool: Option<&str>) {
        let started = self.start_all();
        let permission_server = permission_tool
            .and_then(|tool| split_configured(tool, &self.config))
            .map(|(server, _)| server.to_string());
        let startup = self.pool.timeouts().startup;
        let now = Instant::now();
        join_all(started.into_iter().map(|(name, done)| {
            let must_wait = self.config.server(&name).is_some_and(McpServer::is_flag)
                || permission_server.as_deref() == Some(name.as_str());
            let limit = if must_wait { startup } else { OTHER_SERVER_WAIT };
            let name = name.clone();
            async move {
                let finished = wait_done(done, Some(now + limit)).await;
                // 必須等的伺服器沒有在上限內完成：印一行（之後的失敗仍各自印出原因）。其他伺服器只是仍在背景連線。
                if !finished && must_wait {
                    report(&format!("MCP server '{name}' startup timed out after {}ms; continuing without it", limit.as_millis()));
                }
            }
        }))
        .await;
    }
}

/// Wait until the server's task finishes, or until `deadline`; returns whether it finished in time.
/// A dropped task counts as finished.
async fn wait_done(mut done: watch::Receiver<bool>, deadline: Option<Instant>) -> bool {
    let finished = done.wait_for(|finished| *finished);
    match deadline {
        Some(deadline) => tokio::time::timeout_at(deadline, finished).await.is_ok(),
        None => {
            let _ = finished.await;
            true
        }
    }
}
