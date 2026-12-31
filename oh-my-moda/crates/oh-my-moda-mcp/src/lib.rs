//! MCP (Model Context Protocol) client for ommd.
//!
//! Two transports: stdio (a server spawned from its `--mcp-config` entry,
//! newline-delimited JSON-RPC 2.0 over stdin／stdout) and Streamable HTTP
//! (`type: "http"`, REQ-319 first batch). `type: "sse"` is rejected with an
//! explicit error.

#[cfg(unix)]
mod child_registry;
#[cfg(not(unix))]
#[path = "child_registry_stub.rs"]
mod child_registry;
mod client;
mod connection;
mod era;
mod events;
mod http;
mod modern;
mod outcome;
mod paging;
mod pool;
mod reader;
mod retry;
mod server_error;
mod stderr_tail;
mod subscription;
mod timeouts;
mod transport;

pub use child_registry::{is_exiting, shutdown_all};
pub use client::{McpClient, CLIENT_NAME, PROTOCOL_VERSION};
pub use events::{McpEvent, McpEventKind, McpEventSink};
pub use pool::McpClientPool;
pub use server_error::McpServerError;
pub use subscription::EventUpdate;
pub use timeouts::McpTimeouts;
