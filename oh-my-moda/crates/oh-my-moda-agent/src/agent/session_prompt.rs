use super::Agent;

impl Agent {
    /// 取得取代系統提示的代理提示：session_prompt 優先，否則主會話代理的 prompt
    ///（非空且非內建時取代整段；子代理不查）。回傳 None 時使用預設系統提示。
    pub(super) fn replacement_prompt(&self) -> Option<String> {
        // OQ-6：原代理不在時沿用的 session_prompt，取代系統提示（不附加）。
        if let Some(prompt) = &self.session_prompt {
            return Some(prompt.clone());
        }
        let agent_type_name = self.default_agent_type.as_deref().unwrap_or("default");
        (!self.is_subagent && self.default_agent_type.is_some())
            .then(|| self.subagent_manager.get_agent_type(agent_type_name))
            .flatten()
            .and_then(|at| crate::subagent::session_agent::agent_system_prompt(&at))
    }
}
