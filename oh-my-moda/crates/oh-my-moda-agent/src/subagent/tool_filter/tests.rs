use super::*;
use crate::subagent::AgentType;
use crate::tool::Tool;
use oh_my_moda_config::settings::Settings;
use oh_my_moda_model::traits::{Generation, GenerationChunk, Model};
use serde_json::Value;
use std::collections::HashMap;
use std::pin::Pin;
use std::sync::Arc;
use std::any::Any;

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
        mcp: Default::default(),
        hooks: Default::default(),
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

/// 測試用極簡工具。
struct StubTool;

#[async_trait::async_trait]
impl Tool for StubTool {
    fn name(&self) -> String {
        "stub".into()
    }
    fn description(&self) -> String {
        "stub".into()
    }
    fn as_any(&self) -> &(dyn Any + 'static) {
        self
    }
    async fn invoke(&self, _: Value) -> anyhow::Result<Value> {
        Ok(Value::Null)
    }
}

fn tools_map(names: &[&str]) -> HashMap<String, Arc<dyn Tool>> {
    names
        .iter()
        .map(|n| (n.to_string(), Arc::new(StubTool) as Arc<dyn Tool>))
        .collect()
}

/// `mcp__<伺服器>` 代表該伺服器的全部工具（FR-332-23）。
#[test]
fn mcp_server_prefix_allows_its_own_tools() {
    let filter = ToolFilter::new(Some(&["mcp__ses".to_string()]), None);
    assert!(filter.allows("mcp__ses__ping"));
    assert!(!filter.allows("mcp__other__ping"));
    assert!(!filter.allows("mcp__session__ping"));
}

/// `mcp__se` 不會符合 `mcp__ses__ping`（伺服器前綴須接 `__`）。
#[test]
fn mcp_server_prefix_requires_double_underscore() {
    let filter = ToolFilter::new(Some(&["mcp__se".to_string()]), None);
    assert!(!filter.allows("mcp__ses__ping"));
}

/// 伺服器名稱含非名稱字元（`.`），使用者寫 `mcp__my.server` 也要正規化後命中。
#[test]
fn mcp_server_name_with_dot_is_normalized() {
    let filter = ToolFilter::new(Some(&["mcp__my.server".to_string()]), None);
    assert!(filter.allows("mcp__my_server__ping"));
    assert!(!filter.allows("mcp__other__ping"));
}

/// `disallowedTools: [mcp__ses]` 移除該伺服器的全部工具，保留其他伺服器與內建工具。
#[test]
fn disallowed_mcp_server_removes_only_that_server() {
    let mut tools = tools_map(&["read", "mcp__ses__ping", "mcp__other__ping"]);
    ToolFilter::new(None, Some(&["mcp__ses".to_string()])).retain(&mut tools);
    let mut names: Vec<String> = tools.into_keys().collect();
    names.sort();
    assert_eq!(names, ["mcp__other__ping", "read"]);
}

/// 空 `tools` 搭配 `disallowedTools: [Bash]`：Bash 被移除，Read 保留。
#[test]
fn empty_tools_still_applies_disallowed_tools() {
    let mut tools = tools_map(&["read", "bash"]);
    ToolFilter::new(None, Some(&["Bash".to_string()])).retain(&mut tools);
    let mut names: Vec<String> = tools.into_keys().collect();
    names.sort();
    assert_eq!(names, ["read"]);
}

/// `tools: [Read, mcp__ses__ping]` 只剩這兩個。
#[test]
fn listed_tools_are_the_only_ones_left() {
    let mut tools = tools_map(&["read", "bash", "mcp__ses__ping", "write"]);
    ToolFilter::new(
        Some(&["Read".to_string(), "mcp__ses__ping".to_string()]),
        None,
    )
    .retain(&mut tools);
    let mut names: Vec<String> = tools.into_keys().collect();
    names.sort();
    assert_eq!(names, ["mcp__ses__ping", "read"]);
}

/// `exempt_servers` 登記的主會話內嵌 MCP 伺服器不受 `tools` 限制，仍受 `disallowedTools` 限制（FR-332-22）。
#[test]
fn exempt_mcp_servers_ignore_tools_but_not_disallowed() {
    let mut filter = ToolFilter::new(Some(&["Read".to_string()]), None);
    filter.exempt_servers(["q".to_string()].iter());
    assert!(filter.allows("mcp__q__ping"));
    assert!(!filter.allows("mcp__qq__ping"));
    assert!(!filter.allows("mcp__other__x"));
    let mut denied = ToolFilter::new(Some(&["Read".to_string()]), Some(&["mcp__q".to_string()]));
    denied.exempt_servers(["q".to_string()].iter());
    assert!(!denied.allows("mcp__q__ping"));
}

/// 伺服器名稱正規化後命中：`My.Srv` 對應 `mcp__My_Srv__x`。
#[test]
fn exempt_mcp_server_name_is_normalized() {
    let mut filter = ToolFilter::new(Some(&["Read".to_string()]), None);
    filter.exempt_servers(["My.Srv".to_string()].iter());
    assert!(filter.allows("mcp__My_Srv__x"));
    assert!(!filter.allows("mcp__other__x"));
}
