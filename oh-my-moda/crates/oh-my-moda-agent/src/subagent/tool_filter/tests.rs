use super::*;
use crate::subagent::AgentType;
use oh_my_moda_config::settings::Settings;
use oh_my_moda_model::traits::{Generation, GenerationChunk, Model};
use serde_json::Value;
use std::pin::Pin;
use std::sync::Arc;

/// 記錄每次請求的工具名稱。
#[derive(Default)]
struct RecordingModel(Mutex<Vec<Vec<String>>>);

#[async_trait::async_trait]
impl Model for RecordingModel {
    async fn generate(&self, _prompt: &str, tools: Option<Vec<Value>>) -> anyhow::Result<Generation> {
        let mut names: Vec<String> = tools
            .unwrap_or_default()
            .iter()
            .filter_map(|t| t.pointer("/function/name").and_then(Value::as_str).map(str::to_string))
            .collect();
        names.sort();
        self.0.lock().unwrap().push(names);
        Ok(Generation { thinking: Vec::new(), usage: None, text: "ok".into(), tool_calls: Vec::new() })
    }

    async fn stream(
        &self,
        _prompt: &str,
        _tools: Option<Vec<Value>>,
    ) -> anyhow::Result<Pin<Box<dyn futures::Stream<Item = anyhow::Result<GenerationChunk>> + Send>>> {
        anyhow::bail!("unused")
    }
}

fn agent_with_type(tools: &[&str], settings: Settings) -> (Agent, Arc<RecordingModel>) {
    let model = Arc::new(RecordingModel::default());
    let mut agent = Agent::new(model.clone(), Arc::new(settings));
    agent.subagent_manager.register_agent_type(AgentType {
        name: "custom".into(),
        description: "d".into(),
        prompt: "p".into(),
        tools: tools.iter().map(|t| t.to_string()).collect(),
        model: None,
        default_isolation: None,
        initial_prompt: None,
        disallowed_tools: None,
        is_builtin: false,
        from_repo: false,
        effort: None,
        max_turns: None,
        permission_mode: None,
        skills: Default::default(),
        instructions: Default::default(),
    });
    agent.set_default_agent_type(Some("custom".into()));
    (agent, model)
}

fn filtered(tools: &[&str], settings: Settings) -> Vec<String> {
    let (mut agent, _) = agent_with_type(tools, settings);
    apply(&mut agent);
    let mut names: Vec<String> = agent.tools.into_keys().collect();
    names.sort();
    names
}

#[test]
fn accepts_ommd_and_claude_code_names() {
    for tools in [["read", "bash"], ["Read", "Bash"], ["READ", " bash "]] {
        assert_eq!(filtered(&tools, Settings::default()), ["bash", "read"]);
    }
    assert_eq!(
        filtered(&["EnterWorktree", "ExitWorktree", "TodoWrite", "WebFetch"], Settings::default()),
        ["EnterWorktreeTool", "ExitWorktreeTool", "todowrite", "webfetch"]
    );
    assert_eq!(filtered(&["skill", "read"], Settings::default()), ["Skill", "read"]);
}

#[test]
fn empty_list_keeps_all_and_unmatched_list_keeps_none() {
    let (agent, _) = agent_with_type(&[], Settings::default());
    assert_eq!(filtered(&[], Settings::default()).len(), agent.tools.len());
    assert!(filtered(&["NoSuchTool"], Settings::default()).is_empty());
}

#[test]
fn never_adds_tools_the_parent_excluded() {
    let only_read = Settings { tools: Some(vec!["read".into()]), ..Settings::default() };
    assert_eq!(filtered(&["read", "bash"], only_read), ["read"]);
    let mut denied = Settings::default();
    denied.permissions.deny = vec!["Bash".into()];
    assert_eq!(filtered(&["read", "bash"], denied), ["read"]);
}

#[test]
fn every_builtin_tool_is_known() {
    let (agent, _) = agent_with_type(&[], Settings::default());
    let names: Vec<String> = agent.tools.keys().cloned().collect();
    assert!(unknown_names(&names, &HashSet::new(), |_| false).is_empty());
    let listed = ["Read".to_string(), "Nope".to_string()];
    assert_eq!(unknown_names(&listed, &HashSet::new(), |_| false), ["Nope"]);
}

/// 已設定伺服器的 MCP 工具（可能仍在連線）不算未知；未設定的仍警告（REQ-319 FR-319-18）。
#[test]
fn configured_mcp_tool_is_not_unknown_while_its_server_connects() {
    let listed = ["mcp__s__echo".to_string(), "mcp__nosuch__x".to_string()];
    let configured = |name: &str| name == "mcp__s__echo";
    assert_eq!(unknown_names(&listed, &HashSet::new(), configured), ["mcp__nosuch__x"]);
}

/// `forward_subagent` 路徑也要認得自訂類型並套用清單，且不影響父 agent。
#[tokio::test]
async fn forward_subagent_applies_custom_type_tools() {
    let (agent, model) = agent_with_type(&["Grep", "Read"], Settings::default());
    let before = agent.tools.len();
    agent.forward_subagent("custom", "go", None, None, None).await.unwrap();
    assert_eq!(*model.0.lock().unwrap(), [["grep", "read"]]);
    assert_eq!(agent.tools.len(), before);
}

/// REQ-332 AC-332-07（B3）：`tools`／`disallowedTools` 套用後沒有可用工具才拒絕；空 `tools` 不在此判定。
#[test]
fn no_usable_tools_refuses_only_when_nothing_is_left() {
    let names = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<String>>();
    let usable = |n: &str| n == "Read" || n == "Bash";
    // 全部無效（zt）→ 拒絕。
    assert!(no_usable_tools(&names(&["zt"]), None, usable));
    // 有一個可用 → 不拒絕。
    assert!(!no_usable_tools(&names(&["zt", "Read"]), None, usable));
    // 可用的工具全被 disallowedTools 禁掉 → 拒絕。
    let denied = names(&["Read"]);
    assert!(no_usable_tools(&names(&["Read"]), Some(denied.as_slice()), usable));
    // 空 tools 不判定（空＝全部工具，由 apply 另行處理）。
    assert!(!no_usable_tools(&[], None, usable));
}
