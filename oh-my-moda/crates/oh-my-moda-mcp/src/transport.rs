//! 傳輸層：stdio 與 HTTP 各一個分支（REQ-319 NFR-319-03）。
//! `McpClient` 只透過這裡的方法與連線溝通，其他方法不分傳輸類型。

use crate::client::{CLIENT_NAME, PROTOCOL_VERSION};
use crate::connection::StdioConnection;
use crate::events::McpEventSink;
use crate::http::HttpConnection;
use crate::timeouts::McpTimeouts;
use anyhow::{bail, Result};
use oh_my_moda_config::mcp::McpServer;
use oh_my_moda_config::mcp_transport::McpTransport;
use serde_json::{json, Value};
use std::sync::Arc;
use std::time::Duration;

pub(crate) enum Transport {
    Stdio(StdioConnection),
    Http(Arc<HttpConnection>),
}

impl Transport {
    /// 依傳輸類型連線並完成 `initialize`，回傳連線與 `initialize` 結果。
    pub(crate) async fn connect(
        name: &str,
        server: &McpServer,
        timeouts: McpTimeouts,
        sink: Option<McpEventSink>,
    ) -> Result<(Self, Value)> {
        match server.expanded().transport() {
            McpTransport::Stdio => {
                let conn = StdioConnection::spawn(name, server, sink)?;
                let params = json!({
                    "protocolVersion": PROTOCOL_VERSION,
                    "capabilities": {},
                    "clientInfo": {"name": CLIENT_NAME, "version": env!("CARGO_PKG_VERSION")},
                });
                let init = conn.request("initialize", params, timeouts.startup, "MCP_TIMEOUT").await?;
                conn.notify("notifications/initialized", None).await?;
                Ok((Self::Stdio(conn), init))
            }
            McpTransport::Http => {
                let (conn, init) = HttpConnection::connect(name, server, timeouts, sink).await?;
                let conn = Arc::new(conn);
                conn.set_self_weak(Arc::downgrade(&conn));
                Ok((Self::Http(conn), init))
            }
            McpTransport::Sse => bail!("MCP server '{name}' has type 'sse': SSE MCP transport not yet supported"),
            kind @ McpTransport::Unsupported(_) => {
                bail!("MCP server '{name}' has unsupported type '{kind}' (expected stdio, http or sse); it was not started")
            }
        }
    }

    pub(crate) async fn request(&self, method: &str, params: Value, timeout: Duration, timeout_var: &str) -> Result<Value> {
        match self {
            Self::Stdio(conn) => conn.request(method, params, timeout, timeout_var).await,
            Self::Http(conn) => conn.request(method, params, timeout, timeout_var).await,
        }
    }

    pub(crate) async fn notify(&self, method: &str, params: Option<Value>) -> Result<()> {
        match self {
            Self::Stdio(conn) => conn.notify(method, params).await,
            Self::Http(conn) => conn.notify(method, params).await,
        }
    }

    pub(crate) async fn shutdown(&self) {
        match self {
            Self::Stdio(conn) => conn.shutdown().await,
            Self::Http(conn) => conn.shutdown().await,
        }
    }

    pub(crate) fn is_closed(&self) -> bool {
        match self {
            Self::Stdio(conn) => conn.is_closed(),
            Self::Http(conn) => conn.is_closed(),
        }
    }

    pub(crate) fn take_tools_changed(&self) -> bool {
        match self {
            Self::Stdio(conn) => conn.take_tools_changed(),
            Self::Http(conn) => conn.take_tools_changed(),
        }
    }

    pub(crate) fn redact_value(&self, value: &mut Value) {
        match self {
            Self::Stdio(conn) => conn.redact_value(value),
            Self::Http(conn) => conn.redact_value(value),
        }
    }
}
