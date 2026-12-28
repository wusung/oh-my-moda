//! Tool definitions for the next model request, including tools that MCP
//! servers changed since the previous one (REQ-287 FR-287-11).

use super::AgenticLoop;
use serde_json::Value;

impl AgenticLoop {
    /// Current tool definitions, sorted by name so that the request does not
    /// depend on hash order or on which MCP server started first.
    pub(super) async fn refreshed_tool_definitions(&mut self) -> Vec<Value> {
        if let Some(mcp) = self.mcp.clone() {
            // The loop's tools are cloned from the agent at the start of each
            // turn, so earlier changes have to be applied again as well.
            mcp.refresh().await;
            mcp.offer_in(&mut self.tools);
            // SA-035 P2：offer_in 會把全部 MCP 工具加回，主會話的 tools／disallowedTools 必須再套用。
            self.tool_filter.retain(&mut self.tools);
        }
        let mut definitions = self.tool_definitions();
        definitions.sort_by(|a, b| a["function"]["name"].as_str().cmp(&b["function"]["name"].as_str()));
        definitions
    }
}
