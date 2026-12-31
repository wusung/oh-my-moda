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
                // D-111：本 turn 的首個 Agent tool_use 設定 agent_group_id，其後續複用，
                // 使平行子代理共用同一個 tool_use_id。
                if agent_tool.agent_group_id_is_none() {
                    agent_tool.set_agent_group_id(Some(format!("agent_{}", id)));
                }
                agent_tool.set_parent_tool_use_id(id.to_string());
                agent_tool.set_render_tool_events(self.render_tool_events);
                agent_tool.set_parent_session_id(self.session_id().to_string());
                agent_tool.set_parent_transcript(self.history_recorder.as_ref().and_then(|r| r.transcript_path()));
            }
        }
    }

    /// D-111：在每個 turn 開始時重置 agent_group_id，確保不同 turn 的子代理不共用 tool_use_id。
    pub(crate) fn reset_agent_group_id(&mut self) {
        if let Some(tool) = self.tools.get("Agent") {
            if let Some(agent_tool) = tool.as_any().downcast_ref::<AgentTool>() {
                agent_tool.set_agent_group_id(None);
            }
        }
    }
}
