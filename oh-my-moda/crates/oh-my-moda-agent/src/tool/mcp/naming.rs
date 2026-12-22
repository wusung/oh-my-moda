//! Tool names offered to the model: collisions and the length limit
//! (REQ-287 FR-287-02, FR-287-07, NFR-287-03).

use oh_my_moda_config::mcp_names::full_name;
use serde_json::Value;
use std::collections::BTreeMap;

/// One listed tool with the name it is offered under.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct NamedTool {
    pub(super) name: String,
    pub(super) server: String,
    pub(super) definition: Value,
}

impl NamedTool {
    /// The name used by the server.
    pub(super) fn original(&self) -> &str {
        original_name(&self.definition)
    }
}

pub(super) fn original_name(definition: &Value) -> &str {
    definition.get("name").and_then(Value::as_str).unwrap_or("")
}

/// Name every tool of `servers` (server → `tools/list` entries). Returns the
/// usable tools, ordered by server and then as listed, and one message for
/// each name that cannot be offered.
pub(super) fn assign(servers: &BTreeMap<String, Vec<Value>>, limit: usize) -> (Vec<NamedTool>, Vec<String>) {
    let mut tools = Vec::new();
    for (server, definitions) in servers {
        for definition in definitions.iter().filter(|d| !original_name(d).is_empty()) {
            let name = full_name(server, original_name(definition));
            tools.push(NamedTool { name, server: server.clone(), definition: definition.clone() });
        }
    }
    let mut by_name: BTreeMap<&str, Vec<&NamedTool>> = BTreeMap::new();
    for tool in &tools {
        by_name.entry(&tool.name).or_default().push(tool);
    }
    let problems = by_name.values().filter_map(|same| problem(same, limit)).collect();
    let usable = tools.iter().filter(|t| problem(&by_name[t.name.as_str()], limit).is_none()).cloned().collect();
    (usable, problems)
}

/// Why the tools sharing one name cannot be offered.
fn problem(same: &[&NamedTool], limit: usize) -> Option<String> {
    let first = same.first()?;
    if same.len() > 1 {
        let owners: Vec<String> = same.iter().map(|t| format!("'{}' of server '{}'", t.original(), t.server)).collect();
        return Some(format!("MCP tools not registered: {} share the name '{}'", owners.join(", "), first.name));
    }
    let length = first.name.len();
    (length > limit).then(|| {
        format!(
            "MCP server '{}': tool '{}' not registered: its full name has {length} characters, this model endpoint accepts at most {limit}",
            first.server,
            first.original()
        )
    })
}

#[cfg(test)]
mod tests;
