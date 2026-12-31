//! SA-203（REQ-203 FR-203-03、06）：閘門認的計畫檔 ID 與 `ExitPlanMode` 命名用的是同一個。

use super::*;
use oh_my_moda_config::settings::PermissionMode;
use crate::plan_mode::{PlanModeState, PlanSeq};
use crate::tool::{Tool, WriteTool};
use async_trait::async_trait;
use futures::Stream;
use oh_my_moda_config::settings::Settings;
use oh_my_moda_model::traits::{Generation, GenerationChunk, Model};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::Path;
use std::pin::Pin;
use std::sync::Arc;

struct NoModel;

#[async_trait]
impl Model for NoModel {
    async fn generate(&self, _: &str, _: Option<Vec<Value>>) -> Result<Generation, anyhow::Error> {
        anyhow::bail!("not expected")
    }
    async fn stream(
        &self,
        _: &str,
        _: Option<Vec<Value>>,
    ) -> Result<Pin<Box<dyn Stream<Item = Result<GenerationChunk, anyhow::Error>> + Send>>, anyhow::Error> {
        anyhow::bail!("not expected")
    }
}

fn own(agent: &AgenticLoop, path: &Path) -> bool {
    let target = FileTarget::resolve(&WriteTool, &json!({"path": path}), path.parent().unwrap(), None).unwrap();
    agent.is_own_plan_file(&target)
}

#[test]
fn the_plan_tool_id_wins_over_the_turn_id() {
    let tmp = tempfile::tempdir().unwrap();
    let plans = tmp.path().canonicalize().unwrap();
    for with_tool in [true, false] {
        let mut settings = Settings::default();
        settings.permissions.plans_directory = plans.to_string_lossy().into_owned();
        let settings = Arc::new(settings);
        let mut tools: HashMap<String, Arc<dyn Tool>> = HashMap::new();
        if with_tool {
            let state = PlanModeState::new(PermissionMode::Plan);
            let plan = ExitPlanMode::new(settings.clone(), state, "tool-id".into(), PlanSeq::default());
            tools.insert("ExitPlanMode".to_string(), Arc::new(plan));
        }
        let mut agent = AgenticLoop::new(Arc::new(NoModel), tools, settings);
        agent.set_session_id("turn-id".to_string());
        assert_eq!(own(&agent, &plans.join("tool-id-1.md")), with_tool);
        assert_eq!(own(&agent, &plans.join("turn-id-1.md")), !with_tool);
    }
}

/// 只有主會話的 `write`／`edit` 有例外；子代理與其他寫入工具沒有。
#[test]
fn the_exception_is_for_write_and_edit_of_the_main_session() {
    let tmp = tempfile::tempdir().unwrap();
    let plans = tmp.path().canonicalize().unwrap();
    let mut settings = Settings::default();
    settings.permissions.plans_directory = plans.to_string_lossy().into_owned();
    let tools: HashMap<String, Arc<dyn Tool>> = HashMap::from([
        ("write".to_string(), Arc::new(WriteTool) as _),
        ("other".to_string(), Arc::new(WriteTool) as _),
    ]);
    let mut agent = AgenticLoop::new(Arc::new(NoModel), tools, Arc::new(settings));
    agent.set_session_id("sid".to_string());
    let path = plans.join("sid-1.md");
    let target = FileTarget::resolve(&WriteTool, &json!({"path": path}), &plans, None).unwrap();
    assert_eq!(agent.plan_denial("write", Some(&target)), None);
    assert!(agent.plan_denial("other", Some(&target)).is_some());
    agent.is_subagent = true;
    assert!(agent.plan_denial("write", Some(&target)).is_some());
}

#[test]
fn d384_only_a_local_user_at_a_terminal_can_be_asked() {
    use oh_my_moda_config::settings::PermissionPrompts::{Auto, Deny, User};
    assert!(can_ask(false, true, false, User) && can_ask(false, true, false, Auto));
    assert!(!can_ask(true, true, false, User), "-p");
    assert!(!can_ask(false, false, false, User), "非終端機");
    assert!(!can_ask(false, true, true, User), "遠端");
    assert!(!can_ask(false, true, false, Deny), "prompts none");
}
