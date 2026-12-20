//! Server-pushed MCP events (SA-267／REQ-261, opt-in beta).
//!
//! When a session enables event subscriptions, JSON-RPC notifications that an
//! MCP server sends on its own (`notifications/message`,
//! `notifications/resources/updated`) are turned into [`McpEvent`]s and handed
//! to the session's [`McpEventSink`]. With no sink, notifications are dropped
//! exactly as before.

use serde_json::Value;
use std::sync::Arc;

/// Callback receiving server-pushed events; called from the connection's
/// reader task, so it must not block for long.
pub type McpEventSink = Arc<dyn Fn(McpEvent) + Send + Sync>;

/// Longest summary kept in [`McpEvent::line`] (characters).
const MAX_SUMMARY_CHARS: usize = 240;

/// What the server pushed.
#[derive(Debug, Clone, PartialEq)]
pub enum McpEventKind {
    /// `notifications/message` (MCP logging).
    Message { level: String, logger: Option<String>, data: Value },
    /// `notifications/resources/updated` for a subscribed resource.
    ResourceUpdated { uri: String },
}

/// One event pushed by a named MCP server.
#[derive(Debug, Clone, PartialEq)]
pub struct McpEvent {
    pub server: String,
    pub kind: McpEventKind,
}

impl McpEvent {
    /// Build an event from a notification; `None` for methods that are not
    /// presented as events (progress, cancellation, list_changed, …).
    pub fn from_notification(server: &str, method: &str, params: &Value) -> Option<Self> {
        let text = |key: &str| params.get(key).and_then(Value::as_str).map(str::to_string);
        let kind = match method {
            "notifications/message" => McpEventKind::Message {
                level: text("level").unwrap_or_else(|| "info".into()),
                logger: text("logger"),
                data: params.get("data").cloned().unwrap_or(Value::Null),
            },
            "notifications/resources/updated" => McpEventKind::ResourceUpdated { uri: text("uri")? },
            _ => return None,
        };
        Some(Self { server: server.to_string(), kind })
    }

    /// One-line, length-bounded rendering: `MCP <server>: <summary>`.
    pub fn line(&self) -> String {
        let summary = match &self.kind {
            McpEventKind::Message { level, logger, data } => {
                let data = match data {
                    Value::String(s) => s.clone(),
                    other => other.to_string(),
                };
                match logger {
                    Some(l) => format!("[{}] {}: {}", level, l, data),
                    None => format!("[{}] {}", level, data),
                }
            }
            McpEventKind::ResourceUpdated { uri } => format!("resource updated {}", uri),
        };
        let flat: String = summary.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
        let mut bounded: String = flat.chars().take(MAX_SUMMARY_CHARS).collect();
        if flat.chars().count() > MAX_SUMMARY_CHARS {
            bounded.push('…');
        }
        format!("MCP {}: {}", self.server, bounded)
    }
}
