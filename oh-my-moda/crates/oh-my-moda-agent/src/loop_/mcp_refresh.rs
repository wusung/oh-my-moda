//! Tool definitions for the next model request, including tools that MCP
//! servers changed since the previous one (REQ-287 FR-287-11).

use super::AgenticLoop;
use crate::system_reminder;
use crate::tool::mcp::fill_section;
use oh_my_moda_model::traits::Generation;
use serde_json::Value;

impl AgenticLoop {
    /// The system prompt as sent now. Its instructions section is taken from the
    /// servers connected so far, so a server that connects mid-turn is described
    /// from the next model request on (REQ-319 FR-319-18). `None` when empty.
    pub(super) fn system_text(&self) -> Option<String> {
        let template = self.system_prompt.as_deref()?;
        let section = self.mcp.as_ref().and_then(|mcp| mcp.instructions_section());
        let text = fill_section(template, section.as_deref());
        (!text.trim().is_empty()).then_some(text)
    }

    /// FR-030-07：取代系統提示時，第一則使用者訊息的提醒內容（fill MCP 說明後 wrap）。
    /// 全空白時回 None，請求中不會多出 user 訊息。
    pub(super) fn context_reminder_text(&self) -> Option<String> {
        let reminder = self.context_reminder.as_deref()?;
        let section = self.mcp.as_ref().and_then(|mcp| mcp.instructions_section());
        let filled = fill_section(reminder, section.as_deref());
        let wrapped = system_reminder::wrap(&filled);
        (!wrapped.trim().is_empty()).then_some(wrapped)
    }

    /// Update the system message at the head of `messages` to [`Self::system_text`].
    pub(super) fn refresh_system_message(&self, messages: &mut [Generation]) {
        if self.system_prompt.is_none() {
            return;
        }
        if let (Some(first), Some(text)) = (messages.first_mut(), self.system_text()) {
            first.text = text;
        }
    }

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
