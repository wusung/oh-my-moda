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
