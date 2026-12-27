//! D-095：每個已註冊的內建工具都能以裸名 deny 擋下、以裸名 ask 詢問。
//!
//! 工具清單取自 `Agent`，不是手寫的，因此新增工具而沒有登記名稱時這裡會失敗。
//! MCP 工具在 `d144_tool_wildcards.rs`。
#![cfg(unix)]

use async_trait::async_trait;
use futures::Stream;
use oh_my_moda_agent::Agent;
use oh_my_moda_config::permission_rules::{check_rule_in, RuleList};
use oh_my_moda_config::settings::{PermissionMode, PermissionPrompts, Settings};
use oh_my_moda_config::tool_rules::builtin_fully_denied;
use oh_my_moda_model::traits::{Generation, GenerationChunk, Model, ToolCall};
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::pin::Pin;
use std::sync::{Arc, Mutex};

/// 第一輪要求呼叫 `tool`；記錄第二輪的請求，其中有工具結果。
struct CallOnce {
    tool: String,
    requests: Mutex<Vec<String>>,
}

#[async_trait]
impl Model for CallOnce {
    async fn generate(&self, prompt: &str, _: Option<Vec<Value>>) -> anyhow::Result<Generation> {
        let mut requests = self.requests.lock().unwrap();
        requests.push(prompt.to_string());
        let args = if self.tool == "Skill" { json!({"skill": "probe"}) } else { json!({}) };
        let call = ToolCall { id: "c1".into(), name: self.tool.clone(), args };
        let first = requests.len() == 1;
        let (text, tool_calls) = if first { (String::new(), vec![call]) } else { ("done".into(), vec![]) };
        Ok(Generation { thinking: Vec::new(), usage: None, text, tool_calls })
    }

    async fn stream(
        &self,
        _: &str,
        _: Option<Vec<Value>>,
    ) -> anyhow::Result<Pin<Box<dyn Stream<Item = anyhow::Result<GenerationChunk>> + Send>>> {
        anyhow::bail!("not used")
    }
}

fn agent(tool: &str, settings: Settings) -> (Agent, Arc<CallOnce>) {
    let model = Arc::new(CallOnce { tool: tool.into(), requests: Mutex::default() });
    (Agent::new(model.clone(), Arc::new(settings)), model)
}

/// 預設的工具與 `--tools default` 的工具；前者可能不含只在特定設定下提供的工具。
fn registered() -> BTreeSet<(Option<&'static str>, String)> {
    let names = |tools: Option<&'static str>| {
        let settings = Settings { tools: tools.map(|t| vec![t.to_string()]), ..Settings::default() };
        agent("", settings).0.tools.into_keys().map(move |name| (tools, name)).collect::<Vec<_>>()
    };
    // `sendmessage` 不在預設集合內（REQ-016 AC-016-02），以明確指名的設定涵蓋。
    names(None).into_iter().chain(names(Some("default"))).chain(names(Some("sendmessage"))).collect()
}

/// 以 bypassPermissions 呼叫 `tool` 一次，回傳送給模型的工具結果。需要詢問時交給不存在的
/// 核准工具，結果因此含 `permission prompt tool`。
async fn call(set: Option<&str>, tool: &str, list: RuleList) -> String {
    let mut settings = Settings { tools: set.map(|t| vec![t.to_string()]), ..Settings::default() };
    let permissions = &mut settings.permissions;
    permissions.mode = PermissionMode::BypassPermissions;
    permissions.prompts = PermissionPrompts::User;
    permissions.headless = true;
    permissions.prompt_tool = Some("mcp__none__ask".into());
    match list {
        RuleList::Deny => permissions.deny = vec![tool.into()],
        RuleList::Ask => permissions.ask = vec![tool.into()],
        RuleList::Allow => permissions.allow = vec![tool.into()],
    }
    let (agent, model) = agent(tool, settings);
    agent.run("go".into(), None).await.unwrap();
    let requests = model.requests.lock().unwrap();
    assert_eq!(requests.len(), 2, "{tool}");
    requests[1].clone()
}

/// 環境變數與目前目錄屬於整個行程，因此只有一個測試。
#[test]
fn every_builtin_tool_obeys_bare_deny_and_ask() {
    crate::isolated::isolated!();
    let tmp = tempfile::tempdir().unwrap();
    let skill = tmp.path().join(".claude/skills/probe");
    std::fs::create_dir_all(&skill).unwrap();
    std::fs::write(skill.join("SKILL.md"), "---\nname: probe\ndescription: probe\n---\nbody\n").unwrap();
    std::env::set_current_dir(tmp.path()).unwrap();
    // SAFETY: 這個測試檔只有一個測試，尚未啟動其他執行緒讀取環境變數。
    unsafe {
        std::env::set_var("HOME", tmp.path());
        std::env::set_var("OMMD_TMPDIR", tmp.path());
        std::env::remove_var("OMMD_NONINTERACTIVE");
    }
    let tools = registered();
    let names: BTreeSet<&str> = tools.iter().map(|(_, name)| name.as_str()).collect();
    for expected in ["bash", "create_subagent", "sendmessage", "EnterWorktreeTool", "ExitPlanMode", "Skill"] {
        assert!(names.contains(expected), "沒有取得 {expected}：{names:?}");
    }

    let runtime = tokio::runtime::Runtime::new().unwrap();
    let mut failures = Vec::new();
    for (set, name) in &tools {
        for list in [RuleList::Deny, RuleList::Ask] {
            if let Err(e) = check_rule_in(name, list) {
                failures.push(format!("{list} {name}：規則無效：{}", e.chars().take(30).collect::<String>()));
            }
        }
        let mut denied = Settings::default();
        denied.permissions.deny = vec![name.clone()];
        if !builtin_fully_denied(&denied, name) {
            failures.push(format!("deny {name}：仍提供給模型"));
        }
        let result = runtime.block_on(call(*set, name, RuleList::Deny));
        // `Skill` 在執行前就從工具清單移除。
        if !["denied by settings", "No such tool available"].iter().any(|text| result.contains(text)) {
            failures.push(format!("deny {name}：沒有擋下"));
        }
        let result = runtime.block_on(call(*set, name, RuleList::Ask));
        if !result.contains("permission prompt tool mcp__none__ask failed") {
            failures.push(format!("ask {name}：沒有詢問"));
        }
    }
    assert!(failures.is_empty(), "{} 項：\n{}", failures.len(), failures.join("\n"));
}
