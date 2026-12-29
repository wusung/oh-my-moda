//! `apply_permission_mode` 單元測試（SA-381 裁決 4）。

use super::*;
use crate::agent::tests::{isolated_home, set_home, HOME_LOCK};
use crate::agent::Agent;
use crate::plan_mode::PlanModeState;
use crate::subagent::AgentType;
use oh_my_moda_config::settings::{PermissionMode, Settings};
use oh_my_moda_config::permission_gate;
use oh_my_moda_model::traits::{Generation, Model};
use std::pin::Pin;
use std::sync::Arc;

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
    ) -> Result<Pin<Box<dyn futures::Stream<Item = Result<oh_my_moda_model::traits::GenerationChunk, anyhow::Error>> + Send>>, anyhow::Error> {
        unimplemented!()
    }
}

fn at(permission_mode: Option<PermissionMode>) -> AgentType {
    AgentType {
        name: "t".into(),
        description: "d".into(),
        prompt: "p".into(),
        tools: vec![],
        model: None,
        default_isolation: None,
        initial_prompt: None,
        disallowed_tools: None,
        is_builtin: false,
        effort: None,
        max_turns: None,
        permission_mode,
    }
}

fn agent_with_mode(mode: PermissionMode) -> Agent {
    let mut settings = Settings::default();
    settings.permissions.mode = mode;
    Agent::new(Arc::new(NoModel), Arc::new(settings))
}

#[test]
fn none_does_not_change_mode() {
    let _guard = HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let _home = isolated_home();
    set_home(_home.path());
    let mut agent = agent_with_mode(PermissionMode::Manual);
    let settings = Arc::new(Settings::default());
    apply_permission_mode(&mut agent, &at(None), &settings);
    assert_eq!(agent.plan_mode.get(), PermissionMode::Manual);
}

#[test]
fn acceptedits_applies_override() {
    let _guard = HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let _home = isolated_home();
    set_home(_home.path());
    let mut agent = agent_with_mode(PermissionMode::Manual);
    let settings = Arc::new(Settings::default());
    apply_permission_mode(&mut agent, &at(Some(PermissionMode::AcceptEdits)), &settings);
    assert_eq!(agent.plan_mode.get(), PermissionMode::AcceptEdits);
}

#[test]
fn auto_gated_off_not_applied() {
    let _guard = HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let _home = isolated_home();
    set_home(_home.path());
    let mut agent = agent_with_mode(PermissionMode::Manual);
    let mut settings = Settings::default();
    settings.disable_auto_gate = permission_gate::GateState {
        enabled: true,
        source: Some("test".into()),
        key: Some("disableAutoMode".into()),
    };
    let settings = Arc::new(settings);
    apply_permission_mode(&mut agent, &at(Some(PermissionMode::Auto)), &settings);
    assert_eq!(agent.plan_mode.get(), PermissionMode::Manual);
}

#[test]
fn auto_applied_when_not_gated() {
    let _guard = HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let _home = isolated_home();
    set_home(_home.path());
    let mut agent = agent_with_mode(PermissionMode::Manual);
    let settings = Arc::new(Settings::default());
    apply_permission_mode(&mut agent, &at(Some(PermissionMode::Auto)), &settings);
    assert_eq!(agent.plan_mode.get(), PermissionMode::Auto);
}

#[test]
fn dontask_applies_override() {
    let _guard = HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let _home = isolated_home();
    set_home(_home.path());
    let mut agent = agent_with_mode(PermissionMode::Manual);
    let settings = Arc::new(Settings::default());
    apply_permission_mode(&mut agent, &at(Some(PermissionMode::DontAsk)), &settings);
    assert_eq!(agent.plan_mode.get(), PermissionMode::DontAsk);
}
