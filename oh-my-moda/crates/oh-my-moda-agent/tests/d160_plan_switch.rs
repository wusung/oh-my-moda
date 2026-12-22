//! D-160：會話中以 `/plan`、`/permission-mode` 切換模式後，權限閘門必須照會話的模式判斷。
//!
//! 互動模式走 `AgenticLoop::run`，remote-control 走 `run_streaming`；兩條路徑都驗證。
//! 測試的 stdin 不是 TTY，需要逐次審批的呼叫會直接被拒絕，因此以工具的執行次數判定。

use async_trait::async_trait;
use futures::Stream;
use oh_my_moda_agent::agent::Agent;
use oh_my_moda_agent::plan_mode::PlanModeState;
use oh_my_moda_agent::slash_commands::SlashCommandHandler;
use oh_my_moda_agent::tool::Tool;
use oh_my_moda_agent::AgenticLoop;
use oh_my_moda_config::settings::{PermissionMode, Settings};
use oh_my_moda_model::traits::{Generation, GenerationChunk, Model, ToolCall};
use serde_json::{json, Value};
use std::any::Any;
use std::collections::HashMap;
use std::pin::Pin;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

/// 第一輪呼叫一次指定工具，之後只回文字。
struct ScriptedModel {
    replies: Mutex<Vec<Generation>>,
}

fn text(s: &str) -> Generation {
    Generation { usage: None, text: s.into(), tool_calls: Vec::new() }
}

impl ScriptedModel {
    fn new(tool: &str, args: Value) -> Arc<Self> {
        let call = ToolCall { id: "c1".into(), name: tool.into(), args };
        let first = Generation { usage: None, text: String::new(), tool_calls: vec![call] };
        Arc::new(Self { replies: Mutex::new(vec![text("done"), first]) })
    }
}

#[async_trait]
impl Model for ScriptedModel {
    async fn generate(&self, _p: &str, _t: Option<Vec<Value>>) -> anyhow::Result<Generation> {
        Ok(self.replies.lock().unwrap().pop().unwrap_or_else(|| text("done")))
    }
    async fn stream(
        &self,
        p: &str,
        t: Option<Vec<Value>>,
    ) -> anyhow::Result<Pin<Box<dyn Stream<Item = anyhow::Result<GenerationChunk>> + Send>>> {
        let g = self.generate(p, t).await?;
        Ok(Box::pin(futures::stream::once(async move {
            Ok(GenerationChunk { text: Some(g.text), tool_calls: Some(g.tool_calls) })
        })))
    }
}

struct Counting {
    name: &'static str,
    calls: Arc<AtomicUsize>,
}

#[async_trait]
impl Tool for Counting {
    fn name(&self) -> &'static str {
        self.name
    }
    fn description(&self) -> &'static str {
        "counting test tool"
    }
    fn input_schema(&self) -> Value {
        json!({"type": "object"})
    }
    async fn invoke(&self, _args: Value) -> anyhow::Result<Value> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        Ok(json!({"ok": true}))
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// 回傳工具在（`run`、`run_streaming`）各自的執行次數。
async fn executions(startup: PermissionMode, session: PermissionMode, tool: &'static str) -> (usize, usize) {
    let args = match tool {
        "bash" => json!({"command": "touch d160-marker"}),
        "write" => json!({"path": "d160-marker", "content": "x"}),
        _ => json!({"plan": "1. x"}),
    };
    let mut counts = [0; 2];
    for (streaming, count) in counts.iter_mut().enumerate() {
        let calls = Arc::new(AtomicUsize::new(0));
        let mut tools: HashMap<String, Arc<dyn Tool>> = HashMap::new();
        tools.insert(tool.to_string(), Arc::new(Counting { name: tool, calls: calls.clone() }));
        let mut settings = Settings::default();
        settings.permissions.mode = startup;
        let mut loop_ = AgenticLoop::new(ScriptedModel::new(tool, args.clone()), tools, Arc::new(settings));
        loop_.plan_mode = PlanModeState::new(session);
        if streaming == 1 {
            loop_.run_streaming("go".into(), None, |_| Box::pin(async {})).await.expect("run_streaming");
        } else {
            loop_.run("go".into(), None).await.expect("run");
        }
        *count = calls.load(Ordering::SeqCst);
    }
    (counts[0], counts[1])
}

/// 互動 REPL 的實際路徑：`SlashCommandHandler` 與會話共用同一個 `Agent`。
fn session(startup: PermissionMode) -> (SlashCommandHandler, Arc<Mutex<Agent>>) {
    let model = ScriptedModel::new("read", json!({}));
    let mut settings = Settings::default();
    settings.permissions.mode = startup;
    let agent = Agent::new(model.clone(), Arc::new(settings.clone()));
    let manager = agent.subagent_manager.clone();
    let shared = Arc::new(Mutex::new(agent));
    (SlashCommandHandler::new(model.as_ref(), settings, manager, shared.clone(), None), shared)
}

fn mode_of(agent: &Arc<Mutex<Agent>>) -> PermissionMode {
    agent.lock().unwrap().plan_mode.get()
}

#[tokio::test]
async fn d160_1_slash_plan_toggles_the_session_mode() {
    let (handler, agent) = session(PermissionMode::BypassPermissions);
    assert!(handler.handle_command("/plan").await.unwrap().starts_with("Enabled plan mode"));
    assert_eq!(mode_of(&agent), PermissionMode::Plan);
    let off = handler.handle_command("/plan").await.unwrap();
    assert_eq!(off, "Exited plan mode. Switched to manual mode.");
    assert_eq!(mode_of(&agent), PermissionMode::Manual);
}

#[tokio::test]
async fn d160_1_slash_permission_mode_changes_the_session_mode() {
    let (handler, agent) = session(PermissionMode::BypassPermissions);
    handler.handle_command("/permission-mode plan").await.unwrap();
    assert_eq!(mode_of(&agent), PermissionMode::Plan);
    handler.handle_command("/plan").await.unwrap();
    assert_eq!(mode_of(&agent), PermissionMode::Manual);
}

#[tokio::test]
async fn d160_1_permission_mode_without_argument_shows_the_session_mode() {
    let (handler, _agent) = session(PermissionMode::BypassPermissions);
    handler.handle_command("/plan").await.unwrap();
    assert_eq!(handler.handle_command("/permission-mode").await.unwrap(), "Current permission mode: Plan");
}

#[tokio::test]
async fn d160_2_plan_session_blocks_tools_when_started_with_bypass() {
    let (startup, session) = (PermissionMode::BypassPermissions, PermissionMode::Plan);
    let got = [executions(startup, session, "bash").await, executions(startup, session, "write").await];
    assert_eq!(got, [(0, 0), (0, 0)], "[bash, write] × (run, run_streaming)");
}

#[tokio::test]
async fn d160_3_leaving_plan_requires_approval_even_when_started_with_bypass() {
    let (startup, session) = (PermissionMode::BypassPermissions, PermissionMode::Manual);
    let got = [executions(startup, session, "bash").await, executions(startup, session, "write").await];
    assert_eq!(got, [(0, 0), (0, 0)], "[bash, write] × (run, run_streaming)");
}

#[tokio::test]
async fn d160_4_plan_session_blocks_tools_when_started_with_manual() {
    let (startup, session) = (PermissionMode::Manual, PermissionMode::Plan);
    let got = [executions(startup, session, "bash").await, executions(startup, session, "write").await];
    assert_eq!(got, [(0, 0), (0, 0)], "[bash, write] × (run, run_streaming)");
}

#[tokio::test]
async fn d160_5_exit_plan_mode_runs_in_a_plan_session() {
    let session = PermissionMode::Plan;
    let got = [
        executions(PermissionMode::BypassPermissions, session, "ExitPlanMode").await,
        executions(PermissionMode::Manual, session, "ExitPlanMode").await,
    ];
    assert_eq!(got, [(1, 1), (1, 1)], "[bypass, manual] × (run, run_streaming)");
}

#[tokio::test]
async fn d160_6_bypass_session_still_executes() {
    let mode = PermissionMode::BypassPermissions;
    let got = [executions(mode, mode, "bash").await, executions(mode, mode, "write").await];
    assert_eq!(got, [(1, 1), (1, 1)], "[bash, write] × (run, run_streaming)");
}
