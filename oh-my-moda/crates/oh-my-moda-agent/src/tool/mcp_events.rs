//! Presentation of server-pushed MCP events (SA-267／REQ-261 AC-261-02).
//!
//! When the subscription switch is on (process env
//! `CLAUDE_CODE_EXPERIMENTAL_MCP_EVENTS=1`, or the deprecated settings key
//! `mcpEventSubscriptions` = true), each event is written to stderr as one
//! line (`MCP <server>: <summary>`): visible in the interactive session and,
//! in `-p` mode, kept out of stdout.

use oh_my_moda_mcp::{McpEvent, McpEventSink};
use std::sync::Arc;

/// Event sink for this session, or `None` when subscriptions are off
/// (default; notifications are then dropped as before).
pub fn session_sink() -> Option<McpEventSink> {
    sink_if(oh_my_moda_config::mcp_events::enabled())
}

/// Stderr sink when `enabled`, otherwise `None`.
pub fn sink_if(enabled: bool) -> Option<McpEventSink> {
    enabled.then(|| Arc::new(print) as McpEventSink)
}

fn print(event: McpEvent) {
    oh_my_moda_config::terminal_output::print(|| eprintln!("{}", event.line()));
}
