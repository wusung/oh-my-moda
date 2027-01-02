//! SA-203 Redo（rc.11 驗收 #2／#4、PM 疑點 3／5）：
//! - `/plan` 改到本 session 的模式（開↔關），而不是 slash 指令用的暫時 Agent；
//! - plan 模式由 `/plan` 開啟時，loop 的權限閘與 plan 短路都看實際模式；
//! - ExitPlanMode 不走寫入權限閘（不跳 y/n）；
//! - `permissions.plansDirectory`（camelCase）生效、`plans_directory` 為別名；
//! - 既有不可寫的 plansDirectory 不被 chmod，ExitPlanMode 回錯誤、模式不變。

use async_trait::async_trait;
use futures::Stream;
use oh_my_moda_agent::agent::Agent;
use oh_my_moda_agent::plan_mode::{PlanModeState, PlanSeq};
use oh_my_moda_agent::tool::{ExitPlanMode, Tool};
use oh_my_moda_agent::AgenticLoop;
use oh_my_moda_config::settings::{PermissionMode, PermissionsSettings, Settings};
use oh_my_moda_model::traits::{Generation, GenerationChunk, Model, ToolCall};
use serde_json::{json, Value};
use std::any::Any;
use std::collections::HashMap;
use std::pin::Pin;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use crate::tool;

struct ScriptedModel {
    replies: Mutex<Vec<Generation>>,
}

impl ScriptedModel {
    fn new(tool: &str, args: Value) -> Arc<Self> {
        let call = Generation {
            thinking: Vec::new(), usage: None,
            text: String::new(),
            tool_calls: vec![ToolCall { id: "c1".into(), name: tool.into(), args }],
        };
        let done = Generation { thinking: Vec::new(), usage: None, text: "done".into(), tool_calls: Vec::new() };
        Arc::new(Self { replies: Mutex::new(vec![done, call]) })
    }
}

#[async_trait]
impl Model for ScriptedModel {
    async fn generate(&self, _p: &str, _t: Option<Vec<Value>>) -> anyhow::Result<Generation> {
        let mut r = self.replies.lock().unwrap();
        Ok(r.pop().unwrap_or(Generation { thinking: Vec::new(), usage: None, text: "done".into(), tool_calls: Vec::new() }))
    }
    async fn stream(
        &self,
        p: &str,
        t: Option<Vec<Value>>,
    ) -> anyhow::Result<Pin<Box<dyn Stream<Item = anyhow::Result<GenerationChunk>> + Send>>> {
        let g = self.generate(p, t).await?;
        Ok(Box::pin(futures::stream::once(async move {
            Ok(GenerationChunk { thinking: None, text: Some(g.text), tool_calls: Some(g.tool_calls) })
        })))
    }
}

struct Counting {
    name: &'static str,
    calls: Arc<AtomicUsize>,
}

#[async_trait]
impl Tool for Counting {
    fn name(&self) -> String { self.name.to_string() }
    fn description(&self) -> String {  "counting test tool".to_string() }
    fn input_schema(&self) -> Value { json!({"type": "object"}) }
    async fn invoke(&self, _args: Value) -> anyhow::Result<Value> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        Ok(json!({"ok": true}))
    }
    fn as_any(&self) -> &dyn Any { self }
}

fn run_loop(mode_setting: PermissionMode, session_mode: PermissionMode, tool: &'static str) -> usize {
    let calls = Arc::new(AtomicUsize::new(0));
    let mut tools: HashMap<String, Arc<dyn Tool>> = HashMap::new();
    tools.insert(tool.to_string(), Arc::new(Counting { name: tool, calls: calls.clone() }));
    let mut settings = Settings::default();
    settings.permissions.mode = mode_setting;
    // D-384：固定為 `-p`，在終端機跑測試時 plan 模式的寫入才不會改為詢問。
    settings.permissions.headless = session_mode == PermissionMode::Plan;
    let mut loop_ = AgenticLoop::new(ScriptedModel::new(tool, json!({"path": "x.txt"})), tools, Arc::new(settings));
    loop_.plan_mode = PlanModeState::new(session_mode);
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(loop_.run("go".into(), None)).expect("loop run");
    calls.load(Ordering::SeqCst)
}

#[tokio::test]
async fn slash_plan_toggles_the_session_mode() {
    let mut agent = Agent::new(ScriptedModel::new("read", json!({})), Arc::new(Settings::default()));
    assert_eq!(agent.plan_mode.get(), PermissionMode::Manual);
    let on = agent.handle_slash_command("/plan").await.unwrap().unwrap();
    assert!(on.starts_with("Enabled plan mode"), "{on}");
    assert_eq!(agent.plan_mode.get(), PermissionMode::Plan);
    let off = agent.handle_slash_command("/plan").await.unwrap().unwrap();
    assert_eq!(off, "Exited plan mode. Switched to manual mode.");
    assert_eq!(agent.plan_mode.get(), PermissionMode::Manual);
    let cur = agent.handle_slash_command("/permission-mode").await.unwrap().unwrap();
    assert_eq!(cur, "Current permission mode: Manual");
}

#[tokio::test]
async fn interactive_slash_handler_toggles_the_shared_agent_mode() {
    // 互動 REPL 走 SlashCommandHandler（rc.11 驗收 2b／2c 的實際路徑）。
    use oh_my_moda_agent::slash_commands::SlashCommandHandler;
    let model = ScriptedModel::new("read", json!({}));
    let agent = Agent::new(model.clone(), Arc::new(Settings::default()));
    let manager = agent.subagent_manager.clone();
    let shared = Arc::new(Mutex::new(agent));
    let handler = SlashCommandHandler::new(model.as_ref(), Settings::default(), manager, shared.clone(), None);
    assert!(handler.handle_command("/plan").await.unwrap().starts_with("Enabled plan mode"));
    assert_eq!(shared.lock().unwrap().plan_mode.get(), PermissionMode::Plan);
    assert_eq!(handler.handle_command("/plan").await.unwrap(), "Exited plan mode. Switched to manual mode.");
    assert_eq!(shared.lock().unwrap().plan_mode.get(), PermissionMode::Manual);
}

#[test]
fn plan_mode_from_slash_blocks_writes_in_the_loop() {
    // settings 為 AcceptEdits（寫入本會放行）、session 由 /plan 切到 Plan：寫入工具走 plan 短路、不執行。
    assert_eq!(run_loop(PermissionMode::AcceptEdits, PermissionMode::AcceptEdits, "write"), 1);
    assert_eq!(run_loop(PermissionMode::AcceptEdits, PermissionMode::Plan, "write"), 0);
}

#[test]
fn exit_plan_mode_runs_without_permission_prompt_in_plan_mode() {
    // 非 TTY 下若走寫入閘會被拒（fail-fast），執行次數為 0；不走閘則執行 1 次。
    assert_eq!(run_loop(PermissionMode::Plan, PermissionMode::Plan, "ExitPlanMode"), 1);
    assert_eq!(run_loop(PermissionMode::Manual, PermissionMode::Manual, "ExitPlanMode"), 1);
}

#[test]
fn approved_manual_mode_gates_writes_again() {
    // 核准 accept-manual 後 session 模式＝Manual（settings 仍為 Plan）：寫入回到逐次審批，非 TTY 拒絕。
    assert_eq!(run_loop(PermissionMode::Plan, PermissionMode::Manual, "write"), 0);
    // 核准 accept-auto（AcceptEdits）：寫入直接放行。
    assert_eq!(run_loop(PermissionMode::Plan, PermissionMode::AcceptEdits, "write"), 1);
}

#[test]
fn plans_directory_camel_case_key_and_snake_case_alias() {
    let camel: PermissionsSettings = serde_json::from_value(json!({"plansDirectory": "/tmp/a"})).unwrap();
    assert_eq!(camel.plans_directory, "/tmp/a");
    let snake: PermissionsSettings = serde_json::from_value(json!({"plans_directory": "/tmp/b"})).unwrap();
    assert_eq!(snake.plans_directory, "/tmp/b");
    let unset: PermissionsSettings = serde_json::from_value(json!({})).unwrap();
    assert_eq!(unset.plans_directory, "~/.moda/plans");
}

#[cfg(unix)]
#[tokio::test]
async fn existing_readonly_plans_dir_is_not_chmodded_and_fails() {
    use std::os::unix::fs::PermissionsExt;
    if nix_is_root() {
        return; // root 不受目錄權限限制，本情境不成立
    }
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("ro");
    std::fs::create_dir(&dir).unwrap();
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o500)).unwrap();
    let mut settings = Settings::default();
    settings.permissions.plans_directory = dir.to_string_lossy().into_owned();
    let state = PlanModeState::new(PermissionMode::Plan);
    let tool = ExitPlanMode::new(Arc::new(settings), state.clone(), "s".into(), PlanSeq::default());
    let err = tool.invoke(json!({"plan": "p"})).await.unwrap_err();
    assert!(err.to_string().contains("Permission denied"), "{err}");
    let mode = std::fs::metadata(&dir).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode, 0o500, "existing directory must not be chmod-ed");
    assert_eq!(state.get(), PermissionMode::Plan, "mode unchanged on failure");
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700)).unwrap();
}

#[cfg(unix)]
#[tokio::test]
async fn new_plans_dir_is_0700_and_plan_file_0600() {
    use std::os::unix::fs::PermissionsExt;
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("a/b");
    let mut settings = Settings::default();
    settings.permissions.plans_directory = dir.to_string_lossy().into_owned();
    let tool = ExitPlanMode::new(Arc::new(settings), PlanModeState::new(PermissionMode::Plan), "s".into(), PlanSeq::default());
    let out = tool.invoke(json!({"plan": "# Plan\n1. x\n"})).await.unwrap();
    let file = out["plan_file"].as_str().unwrap();
    assert_eq!(std::fs::read_to_string(file).unwrap(), "# Plan\n1. x\n");
    assert_eq!(std::fs::metadata(file).unwrap().permissions().mode() & 0o777, 0o600);
    assert_eq!(std::fs::metadata(&dir).unwrap().permissions().mode() & 0o777, 0o700);
}

#[test]
fn keep_planning_message_carries_feedback() {
    use oh_my_moda_agent::tool::exit_plan_mode::keep_planning_message;
    assert!(keep_planning_message("split step 2").contains("keep planning: split step 2"));
    assert!(keep_planning_message("").starts_with("User chose to keep planning."));
}

fn nix_is_root() -> bool {
    std::process::Command::new("id").arg("-u").output().map(|o| o.stdout.starts_with(b"0\n")).unwrap_or(false)
}
