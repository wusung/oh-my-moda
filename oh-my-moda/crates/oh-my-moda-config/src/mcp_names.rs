//! MCP tool names as offered to the model (REQ-287 FR-287-02).

use crate::mcp::McpConfig;

/// Replace every character outside `A-Z a-z 0-9 _ -` with `_` (Claude Code).
pub fn normalize(part: &str) -> String {
    part.chars().map(|c| if is_name_char(c) { c } else { '_' }).collect()
}

pub(crate) fn is_name_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '-'
}

/// `mcp__<server>__<tool>` with both parts normalized.
pub fn full_name(server: &str, tool: &str) -> String {
    format!("mcp__{}__{}", normalize(server), normalize(tool))
}

/// Split a full tool name (normalized or written with the original names)
/// into the configured server's original name and the remaining tool part.
/// The longest matching server name wins, so `a__b` is preferred over `a`.
pub fn split_configured<'a>(name: &'a str, config: &'a McpConfig) -> Option<(&'a str, &'a str)> {
    let rest = name.strip_prefix("mcp__")?;
    let tool_after = |prefix: &str| rest.strip_prefix(prefix)?.strip_prefix("__").filter(|t| !t.is_empty());
    let candidates = config.server_names().into_iter().filter_map(|server| {
        let tool = tool_after(server).or_else(|| tool_after(&normalize(server)))?;
        Some((server, tool))
    });
    candidates.max_by_key(|(server, tool)| (server.chars().count(), tool_after(server) == Some(*tool)))
}

#[cfg(test)]
mod tests;
