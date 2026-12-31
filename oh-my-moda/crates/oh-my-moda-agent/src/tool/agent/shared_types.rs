//! D-331：子代理與父代理共用同一份 `SubagentManager`，並同時換掉
//! `Agent` 工具綁定的那一份，使子代理看得到自訂代理。

use crate::agent::Agent;
use crate::subagent::SubagentManager;
use std::sync::Arc;

impl Agent {
    /// 子代理與父代理共用代理清單：同時換掉 `Agent` 工具綁定的那一份（D-331）。
    pub(crate) fn share_subagent_types(&mut self, manager: &Arc<SubagentManager>) {
        self.subagent_manager = manager.clone();
        if self.tools.contains_key("Agent") {
            let tool = super::AgentTool::with_settings(manager.clone(), self.settings.clone());
            self.tools.insert("Agent".to_string(), Arc::new(tool));
        }
    }
}
