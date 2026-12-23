//! D-065（REQ-203 FR-203-07、REQ-016 FR-016-07）：模型硬呼叫不在工具清單的工具時不執行，
//! tool_result 為 `is_error: true`，訊息與 Claude Code 逐字相同；主代理（`run`／`run_streaming`）
//! 與子代理一致，且不限 PlanMode 工具。

use async_trait::async_trait;
use futures::Stream;
use oh_my_moda_agent::AgenticLoop;
use oh_my_moda_agent::agent::Agent;
use oh_my_moda_config::settings::{PermissionMode, PermissionPrompts, Settings};
use oh_my_moda_model::traits::{Generation, GenerationChunk, Model, ToolCall};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::pin::Pin;
use std::sync::{Arc, Mutex};

const SUB_MARK: &str = "SUBPROBE";

fn expected(name: &str) -> String {
    format!("No such tool available: {name}. {name} is disabled for this session, in subagents as well as here.")
}

/// 依序回腳本中的工具呼叫，之後回文字；subagent（prompt 只含 SUB_MARK）另用一份腳本。
struct ScriptedModel {
    main: Mutex<Vec<(String, Value)>>,
    sub: Mutex<Vec<(String, Value)>>,
    sub_prompts: Mutex<Vec<String>>,
}

impl ScriptedModel {
    fn new(main: Vec<(&str, Value)>, sub: Vec<(&str, Value)>) -> Arc<Self> {
        let own = |v: Vec<(&str, Value)>| Mutex::new(v.into_iter().rev().map(|(n, a)| (n.to_string(), a)).collect());
        Arc::new(Self { main: own(main), sub: own(sub), sub_prompts: Mutex::new(Vec::new()) })
    }
}

#[async_trait]
impl Model for ScriptedModel {
    async fn generate(&self, prompt: &str, _tools: Option<Vec<Value>>) -> anyhow::Result<Generation> {
        let is_sub = prompt.contains(SUB_MARK) && !prompt.contains("MAIN_AGENT");
        if is_sub {
            self.sub_prompts.lock().unwrap().push(prompt.to_string());
        }
        let next = if is_sub { &self.sub } else { &self.main }.lock().unwrap().pop();
        let tool_calls = next
            .map(|(name, args)| vec![ToolCall { id: format!("call_{name}"), name, args }])
            .unwrap_or_default();
        Ok(Generation { thinking: Vec::new(), usage: None, text: "ok".to_string(), tool_calls })
    }

    async fn stream(
        &self,
        prompt: &str,
        tools: Option<Vec<Value>>,
    ) -> anyhow::Result<Pin<Box<dyn Stream<Item = anyhow::Result<GenerationChunk>> + Send>>> {
        let g = self.generate(prompt, tools).await?;
        Ok(Box::pin(futures::stream::once(async move {
            Ok(GenerationChunk { thinking: None, text: Some(g.text), tool_calls: Some(g.tool_calls) })
        })))
    }
}

fn settings(mode: PermissionMode) -> Settings {
    let mut s = Settings::default();
    s.permissions.mode = mode;
    s.permissions.prompts = PermissionPrompts::Deny;
    s
}

/// Claude Code 在每個權限模式都回同一訊息（不先判定權限、不送分類器）。
const MODES: [PermissionMode; 6] = [
    PermissionMode::Manual,
    PermissionMode::AcceptEdits,
    PermissionMode::Plan,
    PermissionMode::Auto,
    PermissionMode::DontAsk,
    PermissionMode::BypassPermissions,
];

fn calls() -> Vec<(&'static str, Value)> {
    vec![
        ("ExitPlanMode", json!({"plan": "# Plan"})),
        ("EnterPlanMode", json!({})),
        ("bash", json!({"command": "echo hi"})),
    ]
}

/// 工具清單為空的主迴圈。
fn empty_loop(mode: PermissionMode) -> AgenticLoop {
    let mut l = AgenticLoop::new(ScriptedModel::new(calls(), vec![]), HashMap::new(), Arc::new(settings(mode)));
    l.render_tool_events = false;
    l
}

#[tokio::test]
async fn d065_run_reports_missing_tool_like_claude_code_in_every_mode() {
    let want: Vec<(Value, Value)> = calls().iter().map(|(n, _)| (json!(true), json!(expected(n)))).collect();
    for mode in MODES {
        let label = format!("{mode:?}");
        let mut l = empty_loop(mode);
        let events = Arc::new(Mutex::new(Vec::<Value>::new()));
        let sink = events.clone();
        l.event_sink = Some(Box::new(move |ev: Value| sink.lock().unwrap().push(ev)));
        l.run("go".to_string(), None).await.expect("loop must finish");
        let got: Vec<(Value, Value)> = events
            .lock()
            .unwrap()
            .iter()
            .map(|ev| ev["message"]["content"][0].clone())
            .filter(|b| b["type"] == "tool_result")
            .map(|b| (b["is_error"].clone(), b["content"].clone()))
            .collect();
        assert_eq!(got, want, "mode={label}");
    }
}

#[tokio::test]
async fn d065_run_streaming_reports_missing_tool_like_claude_code_in_every_mode() {
    let want: Vec<String> =
        calls().iter().map(|(n, _)| format!("\x00TOOL_CALL_ERROR:call_{n}\n{}", expected(n))).collect();
    for mode in MODES {
        let label = format!("{mode:?}");
        let mut l = empty_loop(mode);
        let chunks = Arc::new(Mutex::new(Vec::<String>::new()));
        let sink = chunks.clone();
        l.run_streaming("go".to_string(), None, move |s: String| {
            let sink = sink.clone();
            Box::pin(async move { sink.lock().unwrap().push(s) })
        })
        .await
        .expect("loop must finish");
        let got: Vec<String> =
            chunks.lock().unwrap().iter().filter(|c| c.starts_with("\x00TOOL_CALL_")).cloned().collect();
        assert_eq!(got, want, "mode={label}");
    }
}

#[tokio::test]
async fn d065_subagent_reports_missing_tool_like_claude_code() {
    let agent_call = ("Agent", json!({"description": "probe", "prompt": SUB_MARK}));
    let model = ScriptedModel::new(vec![agent_call], vec![("NoSuchTool", json!({}))]);
    let agent = Agent::new(model.clone(), Arc::new(settings(PermissionMode::BypassPermissions)));
    agent.run("MAIN_AGENT go".to_string(), None).await.expect("main run");
    let prompts = model.sub_prompts.lock().unwrap();
    assert_eq!(prompts.len(), 2, "subagent 收到錯誤後應續行");
    assert!(prompts[1].contains(&expected("NoSuchTool")), "{}", prompts[1]);
}
