//! `apply_permission_mode`（SA-381、REQ-332 FR-332-12）。

use super::*;
use crate::agent::tests::{isolated_home, set_home, HOME_LOCK};
use crate::subagent::builtin_agent_types;
use oh_my_moda_config::permission_gate::GateState;
use oh_my_moda_model::traits::{Generation, GenerationChunk, Model};
use std::pin::Pin;
use std::sync::Arc;

struct NoModel;

#[async_trait::async_trait]
impl Model for NoModel {
    async fn generate(&self, _: &str, _: Option<Vec<serde_json::Value>>) -> Result<Generation, anyhow::Error> {
        unimplemented!()
    }

    async fn stream(
        &self,
        _: &str,
        _: Option<Vec<serde_json::Value>>,
    ) -> Result<Pin<Box<dyn futures::Stream<Item = Result<GenerationChunk, anyhow::Error>> + Send>>, anyhow::Error> {
        unimplemented!()
    }
}

/// 主會話模式 `main`、代理檔的值 `own` → 子代理的模式。
fn effective(main: PermissionMode, own: Option<PermissionMode>, auto_disabled: bool) -> PermissionMode {
    let mut settings = Settings::default();
    settings.permissions.mode = main;
    if auto_disabled {
        settings.disable_auto_gate =
            GateState { enabled: true, source: Some("test".into()), key: Some("disableAutoMode".into()) };
    }
    let settings = Arc::new(settings);
    let mut agent = Agent::new(Arc::new(NoModel), settings.clone());
    let mut agent_type = builtin_agent_types().remove(0);
    agent_type.permission_mode = own;
    apply_permission_mode(&mut agent, &agent_type, &settings);
    agent.plan_mode.get()
}

#[test]
fn agent_value_is_applied_unless_auto_is_unavailable() {
    use PermissionMode::{AcceptEdits, Auto, DontAsk, Manual};
    let _guard = HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let home = isolated_home();
    set_home(home.path());
    for main in [Manual, DontAsk] {
        assert_eq!(effective(main, None, false), main);
        assert_eq!(effective(main, Some(AcceptEdits), false), AcceptEdits);
        assert_eq!(effective(main, Some(Auto), false), Auto);
        assert_eq!(effective(main, Some(Auto), true), main, "auto 停用時沿用主會話");
        assert_eq!(effective(main, Some(AcceptEdits), true), AcceptEdits, "停用 auto 不影響其他值");
    }
}
