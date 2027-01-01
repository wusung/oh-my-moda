//! REQ-401：agent 定義與 `--agent` 的 `disallowedTools` 參數項進入子代理的 deny；欄位表涵蓋各工具。

use super::AgentTool;
use crate::agent::tests::{isolated_home, set_home, HOME_LOCK};
use crate::agent::Agent;
use crate::subagent::session_agent::{apply_to_agent, resolve};
use oh_my_moda_config::permission_rules::param::knows_field;
use oh_my_moda_config::settings::Settings;
use oh_my_moda_model::traits::{Generation, GenerationChunk, Model};
use std::pin::Pin;
use std::sync::Arc;

const RULE: &str = "Agent(model:opus)";

struct NoModel;

#[async_trait::async_trait]
impl Model for NoModel {
    async fn generate(&self, _: &str, _: Option<Vec<serde_json::Value>>) -> anyhow::Result<Generation> {
        anyhow::bail!("model is not used")
    }
    async fn stream(
        &self,
        _: &str,
        _: Option<Vec<serde_json::Value>>,
    ) -> anyhow::Result<Pin<Box<dyn futures::Stream<Item = anyhow::Result<GenerationChunk>> + Send>>> {
        anyhow::bail!("model is not used")
    }
}

/// 主會話，多登記一個 `disallowedTools` 含參數項的代理類型 `sa415`。
fn parent() -> Agent {
    let agent = Agent::new(Arc::new(NoModel), Arc::new(Settings::default()));
    let mut kind = agent.subagent_manager.get_agent_type("general-purpose").expect("內建代理");
    kind.name = "sa415".to_string();
    kind.is_builtin = false;
    kind.disallowed_tools = Some(vec![RULE.to_string()]);
    agent.subagent_manager.register_agent_type(kind);
    agent
}

fn child(parent: &Agent, kind: &str) -> Agent {
    let tool = parent.tools.get("Agent").expect("Agent 工具");
    let tool = tool.as_any().downcast_ref::<AgentTool>().expect("Agent 工具型別");
    tool.build_exec_subagent(kind, None).expect("建立子代理")
}

fn denies(agent: &Agent) -> bool {
    agent.settings.permissions.deny.iter().any(|r| r == RULE)
}

#[test]
fn definition_rules_reach_subagent_and_nested_subagent() {
    let _guard = HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let home = isolated_home();
    set_home(home.path());
    let parent = parent();
    assert!(!denies(&parent));
    assert!(!denies(&child(&parent, "general-purpose")), "對照：沒有定義規則");
    let sub = child(&parent, "sa415");
    assert!(denies(&sub));
    assert!(denies(&child(&sub, "general-purpose")), "巢狀子代理");
    assert!(denies(&parent.build_exec_agent("sa415")));
    assert!(!denies(&parent.build_exec_agent("general-purpose")));
}

#[test]
fn main_session_agent_rules_apply_to_session_and_subagents() {
    let _guard = HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let home = isolated_home();
    set_home(home.path());
    let mut parent = parent();
    let session = resolve(&Some("sa415".into()), &None, &parent.subagent_manager).unwrap().expect("代理存在");
    apply_to_agent(&mut parent, &session);
    assert!(denies(&parent));
    assert!(parent.tools.contains_key("Agent"), "參數項不移除整個工具");
    assert!(denies(&child(&parent, "general-purpose")));
}

#[test]
fn field_tables_cover_every_tool_schema() {
    let _guard = HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let home = isolated_home();
    set_home(home.path());
    let agent = Agent::new(Arc::new(NoModel), Arc::new(Settings::default()));
    let mut missing = Vec::new();
    for (name, tool) in &agent.tools {
        let schema = tool.input_schema();
        let fields = schema["properties"].as_object().into_iter().flat_map(|p| p.keys());
        missing.extend(fields.filter(|f| !knows_field(name, f)).map(|f| format!("{name}.{f}")));
    }
    assert!(missing.is_empty(), "欄位表沒有列到：{missing:?}");
}
