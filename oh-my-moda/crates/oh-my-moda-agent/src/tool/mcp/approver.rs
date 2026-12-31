//! D-440：子代理使用父會話的 `--permission-prompt-tool`。
//!
//! 子代理刻意不設定 `agent.mcp`（見 `tool/agent.rs`），核准工具所在的會話另外借給它。
//! 這個參照只供 `ask_prompt_tool` 使用，不影響子代理的工具清單；核准工具本身也不提供給子代理。

use super::{McpServerTool, McpSession};
use crate::agent::Agent;
use crate::session_rules::SessionRules;
use crate::tool::Tool;
use oh_my_moda_config::mcp_names::{normalize, split_configured};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError, Weak};

/// 隨 [`SessionRules`] 由父代理傳給各層子代理。只持弱參照，不延長會話的生命期。
#[derive(Clone, Default)]
pub(crate) struct Approver(Arc<Mutex<Weak<McpSession>>>);

impl Approver {
    fn lend(&self, session: &Arc<McpSession>) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = Arc::downgrade(session);
    }

    pub(crate) fn session(&self) -> Option<Arc<McpSession>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).upgrade()
    }
}

impl Agent {
    /// 子代理要沿用的會話規則；本代理有 MCP 會話時一併借出（子代理沒有，不會覆蓋父會話的）。
    pub(crate) fn rules_for_subagents(&self) -> SessionRules {
        if let Some(session) = &self.mcp {
            self.session_rules.approver.lend(session);
        }
        self.session_rules.clone()
    }
}

impl McpSession {
    /// 同 [`Self::offer_in`]，但不提供 `--permission-prompt-tool` 指定的工具。
    pub(crate) fn offer_to_subagent(self: &Arc<Self>, offered: &mut HashMap<String, Arc<dyn Tool>>) {
        self.offer_in(offered);
        let prompt_tool = self.settings.permissions.prompt_tool.as_deref();
        let Some((server, name)) = prompt_tool.and_then(|t| split_configured(t, &self.config)) else {
            return;
        };
        offered.retain(|_, tool| {
            let tool = tool.as_any().downcast_ref::<McpServerTool>();
            !tool.is_some_and(|t| t.server() == server && normalize(t.original_name()) == normalize(name))
        });
    }
}
