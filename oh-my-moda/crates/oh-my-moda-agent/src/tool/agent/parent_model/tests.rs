//! SA-355 c-2a：父 agent 每次 run 同步「不再詢問」規則給 `Agent` 工具（與模型同步相同）。

use crate::agent::Agent;
use crate::tool::agent::AgentTool;
use crate::tool::Tool;
use oh_my_moda_config::settings::Settings;
use oh_my_moda_model::traits::{Generation, GenerationChunk, Model};
use std::sync::Arc;

struct NoModel;

#[async_trait::async_trait]
impl Model for NoModel {
    async fn generate(&self, _: &str, _: Option<Vec<serde_json::Value>>) -> anyhow::Result<Generation> {
        anyhow::bail!("unused")
    }
    async fn stream(
        &self,
        _: &str,
        _: Option<Vec<serde_json::Value>>,
    ) -> anyhow::Result<std::pin::Pin<Box<dyn futures::Stream<Item = anyhow::Result<GenerationChunk>> + Send>>> {
        anyhow::bail!("unused")
    }
}

/// 回傳 (父 agent, 已註冊的 Agent 工具)。
fn parent_with_agent_tool() -> (Agent, Arc<AgentTool>) {
    let settings = Arc::new(Settings::default());
    let mut agent = Agent::new(Arc::new(NoModel), Arc::clone(&settings));
    let manager = Arc::new(crate::subagent::SubagentManager::new(Settings::default()));
    let tool = Arc::new(AgentTool::with_settings(manager, settings));
    agent.tools.insert("Agent".to_string(), tool.clone() as Arc<dyn Tool>);
    (agent, tool)
}

/// 工具看到的會話規則（同步後）：有無 allow 規則。
fn tool_sees(tool: &AgentTool, rule: &str) -> bool {
    let rules = tool.session_rules_for_test();
    rules.applied_to(&Settings::default()).is_some_and(|s| s.permissions.allow.iter().any(|r| r == rule))
}

#[test]
fn run_sync_passes_session_rules_to_the_agent_tool() {
    let (agent, tool) = parent_with_agent_tool();
    agent.session_rules.add("WebFetch(domain:x.com)");
    assert!(!tool_sees(&tool, "WebFetch(domain:x.com)"), "同步前工具不應看到規則");
    agent.model_shared_with_subagents();
    assert!(tool_sees(&tool, "WebFetch(domain:x.com)"), "同步後工具應看到規則");
}

#[test]
fn rules_added_after_a_run_reach_the_tool_only_on_the_next_sync() {
    let (agent, tool) = parent_with_agent_tool();
    agent.model_shared_with_subagents();
    agent.session_rules.add("mcp__a__b");
    assert!(!tool_sees(&tool, "mcp__a__b"), "未同步前不應看到（對照組）");
    agent.model_shared_with_subagents();
    assert!(tool_sees(&tool, "mcp__a__b"));
}

#[test]
fn sync_shares_the_same_rule_set_not_a_copy_of_the_empty_one() {
    let (agent, tool) = parent_with_agent_tool();
    agent.model_shared_with_subagents();
    agent.session_rules.add("WebFetch(domain:y.com)");
    assert!(tool_sees(&tool, "WebFetch(domain:y.com)"), "同一份內容：主會話後加入的規則，之後直接看得到");
}
