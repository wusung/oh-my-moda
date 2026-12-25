use crate::loop_::AgenticLoop;
use crate::tool::agent::AgentTool;
use crate::tool::Tool;
use std::sync::Arc;

impl AgenticLoop {
    /// REQ-071: set parent_tool_use_id for forwarded subagent events.
    pub fn set_parent_tool_use_id(&mut self, id: String) {
        self.parent_tool_use_id = Some(id);
    }

    /// REQ-071: tag the Agent tool call so subagent events carry `parent_tool_use_id`.
    pub(crate) fn tag_agent_tool_call(&self, tool: &Arc<dyn Tool>, name: &str, id: &str) {
        if name == "Agent" {
            if let Some(agent_tool) = tool.as_any().downcast_ref::<AgentTool>() {
                agent_tool.set_parent_tool_use_id(id.to_string());
                agent_tool.set_render_tool_events(self.render_tool_events);
            }
        }
    }
}
