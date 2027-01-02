//! MCP (Model Context Protocol) client for ommd.
//!
//! Three transports: stdio (a server spawned from its `--mcp-config` entry,
//! newline-delimited JSON-RPC 2.0 over stdin／stdout), Streamable HTTP
//! (`type: "http"`, REQ-319 first batch) and WebSocket (`type: "ws"`, D-087).
//! `type: "sse"` is rejected with an explicit error.

#[cfg(unix)]
mod child_registry;
#[cfg(not(unix))]
#[path = "child_registry_stub.rs"]
mod child_registry;
mod client;
mod connection;
mod era;
mod events;
mod headers_helper;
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
mod ws;

pub use child_registry::{is_exiting, shutdown_all};
pub use client::{McpClient, ResendCheck, CLIENT_NAME, PROTOCOL_VERSION};
pub use events::{McpEvent, McpEventKind, McpEventSink};
pub use pool::McpClientPool;
pub use server_error::McpServerError;
pub use subscription::EventUpdate;
pub use timeouts::McpTimeouts;
