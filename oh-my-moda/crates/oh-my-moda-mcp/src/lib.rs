//! MCP (Model Context Protocol) client for ommd.
//!
//! Only the stdio transport is implemented: a server is spawned from its
//! `--mcp-config` entry (`command`／`args`／`env`) and spoken to with
//! newline-delimited JSON-RPC 2.0 over stdin／stdout. Servers configured with
//! only a `url` (HTTP／SSE) are rejected with an explicit error.

mod client;
mod connection;
mod pool;
mod stderr_tail;
mod timeouts;

pub use client::{McpClient, CLIENT_NAME, PROTOCOL_VERSION};
pub use pool::McpClientPool;
pub use timeouts::McpTimeouts;
