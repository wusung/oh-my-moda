//! SA-305：每次送模型請求前同步 MCP 個別工具（第一次探索、`list_changed` 重整），
//! 工具名上限依目前模型的端點型別（`Model::tool_name_limit`，Lead OQ-3）。

use super::AgenticLoop;
use serde_json::Value;

impl AgenticLoop {
    /// [`AgenticLoop::tool_definitions`] after refreshing the MCP tools.
    pub(super) async fn synced_tool_definitions(&mut self) -> Vec<Value> {
        let limit = self.model.tool_name_limit();
        crate::tool::mcp_tool::sync_tools(&mut self.tools, limit).await;
        self.tool_definitions()
    }
}
