//! MCP (Model Context Protocol) client for ommd.
//!
//! Only the stdio transport is implemented: a server is spawned from its
//! `--mcp-config` entry (`command`／`args`／`env`) and spoken to with
//! newline-delimited JSON-RPC 2.0 over stdin／stdout. Servers configured with
//! only a `url` (HTTP／SSE) are rejected with an explicit error.

#[cfg(unix)]
mod child_registry;
#[cfg(not(unix))]
#[path = "child_registry_stub.rs"]
mod child_registry;
mod client;
mod connection;
mod events;
mod paging;
mod pool;
mod reader;
mod stderr_tail;
mod timeouts;

pub use child_registry::shutdown_all;
pub use client::{McpClient, CLIENT_NAME, PROTOCOL_VERSION};
pub use events::{McpEvent, McpEventKind, McpEventSink};
pub use pool::McpClientPool;
pub use timeouts::McpTimeouts;
