//! D-313 單元測試：subagent 的權限模式與父會話共用，父會話切換後立即生效。

use crate::agent::Agent;
use crate::tool::agent::AgentTool;
use oh_my_moda_config::settings::{PermissionMode, Settings};
use oh_my_moda_model::traits::{Generation, GenerationChunk, Model};
use std::pin::Pin;
use std::sync::Arc;

static HOME_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// 隔離 HOME，避免開發者真實的設定影響 `Agent::new`。
fn isolate_home() -> tempfile::TempDir {
    let home = tempfile::Builder::new().prefix("ommd-d313-home-").tempdir().expect("create isolated home");
    // SAFETY: 測試持有 HOME_LOCK，同一時間只有一個測試改寫 HOME。
    unsafe { std::env::set_var("HOME", home.path()) };
    home
}

/// 不呼叫模型的 stub：這些測試只檢查權限模式與工具清單。
struct NoModel;

#[async_trait::async_trait]
impl Model for NoModel {
    async fn generate(&self, _prompt: &str, _tools: Option<Vec<serde_json::Value>>) -> Result<Generation, anyhow::Error> {
        Ok(Generation { thinking: Vec::new(), usage: None, text: "OK".to_string(), tool_calls: Vec::new() })
    }

    async fn stream(
        &self,
        _prompt: &str,
        _tools: Option<Vec<serde_json::Value>>,
    ) -> Result<Pin<Box<dyn futures::Stream<Item = Result<GenerationChunk, anyhow::Error>> + Send>>, anyhow::Error> {
        unimplemented!()
    }
}

fn settings_with(mode: PermissionMode) -> Settings {
    let mut settings = Settings::default();
    settings.permissions.mode = mode;
    settings
}

/// 父會話，啟動時的模式為 `mode`；`sync` 為 true 時模擬 `run()` 前的同步。
fn parent(settings: &Settings, sync: bool) -> Agent {
    let agent = Agent::new(Arc::new(NoModel), Arc::new(settings.clone()));
    if sync {
        agent.sync_parent_plan_mode();
    }
    agent
}

/// 透過父會話的 `Agent` 工具建立 subagent（與 `invoke` 內的建立路徑相同）。
fn subagent_of(parent: &Agent, settings: &Settings) -> Agent {
    let tool = parent.tools.get("Agent").expect("父會話應有 Agent 工具");
    let agent_tool = tool.as_any().downcast_ref::<AgentTool>().expect("Agent 工具型別");
    agent_tool.new_subagent(Arc::new(NoModel), Arc::new(settings.clone()))
}

/// (d) 子代理建立之後父會話才切換：子代理讀到新模式；對照組（未同步）維持啟動時的值。
#[test]
fn plan_mode_switch_reaches_running_subagent() {
    let _guard = HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let _home = isolate_home();
    let settings = settings_with(PermissionMode::BypassPermissions);

    let parent = parent(&settings, true);
    let sub = subagent_of(&parent, &settings);
    assert_eq!(sub.plan_mode.get(), PermissionMode::BypassPermissions, "建立時應採用父會話的模式");

    parent.plan_mode.set(PermissionMode::Plan);
    assert_eq!(sub.plan_mode.get(), PermissionMode::Plan, "父會話切到 plan 後，子代理應立即讀到");

    parent.plan_mode.set(PermissionMode::Manual);
    assert_eq!(sub.plan_mode.get(), PermissionMode::Manual, "父會話再切回 manual，子代理也應跟著變");

    // 對照組：未同步的父會話，子代理不跟隨切換。
    let unsynced = parent_without_sync(&settings);
    let control = subagent_of(&unsynced, &settings);
    unsynced.plan_mode.set(PermissionMode::Plan);
    assert_eq!(control.plan_mode.get(), PermissionMode::BypassPermissions, "對照：未同步時沿用啟動時的值");
}

fn parent_without_sync(settings: &Settings) -> Agent {
    parent(settings, false)
}

/// (e) `build_exec_agent` 建出的代理與父會話共用模式，且不含計畫模式工具；對照：父會話仍有這兩個工具。
#[test]
fn plan_mode_is_shared_by_build_exec_agent() {
    let _guard = HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let _home = isolate_home();
    let settings = settings_with(PermissionMode::BypassPermissions);

    let parent = parent(&settings, true);
    parent.plan_mode.set(PermissionMode::Plan);
    let exec = parent.build_exec_agent("general-purpose");
    assert_eq!(exec.plan_mode.get(), PermissionMode::Plan, "建立時應採用父會話當下的模式");

    parent.plan_mode.set(PermissionMode::Manual);
    assert_eq!(exec.plan_mode.get(), PermissionMode::Manual, "父會話切換後，exec 代理應立即讀到");

    assert!(!exec.tools.contains_key("EnterPlanMode"), "exec 代理不應有 EnterPlanMode");
    assert!(!exec.tools.contains_key("ExitPlanMode"), "exec 代理不應有 ExitPlanMode");
    assert!(parent.tools.contains_key("EnterPlanMode") && parent.tools.contains_key("ExitPlanMode"), "對照：父會話應有計畫模式工具");
}
