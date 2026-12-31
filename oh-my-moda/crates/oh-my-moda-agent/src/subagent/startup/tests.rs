//! 子代理啟動設定的指示檔範圍（REQ-332 FR-332-16）。

use super::*;
use crate::agent::system_prompt_parts::{read_claude_md, write_claude_md};
use crate::agent::tests::{isolated_home, set_home, HOME_LOCK};
use crate::subagent::builtin_agent_types;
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

/// 套用後的指示檔文字與範圍；套用前的文字是 `BEFORE`。
fn applied(name: &str, change: impl Fn(&mut AgentType)) -> (Option<String>, Instructions) {
    let settings = Arc::new(Settings::default());
    let mut agent = Agent::new(Arc::new(NoModel), settings.clone());
    write_claude_md(&agent.claude_md, Some("BEFORE".to_string()));
    let mut def = builtin_agent_types().into_iter().find(|t| t.name == name).unwrap();
    change(&mut def);
    apply(&mut agent, &def, &settings);
    (read_claude_md(&agent.claude_md), agent.claude_md.scope())
}

#[test]
fn only_a_narrower_scope_replaces_the_loaded_instructions() {
    let _guard = HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let home = isolated_home();
    set_home(home.path());
    let before = Some("BEFORE".to_string());
    assert_eq!(applied("general-purpose", |_| {}), (before.clone(), Instructions::All));
    assert_eq!(applied("general-purpose", |d| d.instructions = Instructions::ManagedOnly), (None, Instructions::ManagedOnly));
    for name in ["explorer", "plan"] {
        assert_eq!(applied(name, |_| {}), (None, Instructions::None), "{name}");
        assert_eq!(applied(name, |d| d.is_builtin = false), (before.clone(), Instructions::All), "自訂的同名代理照常載入：{name}");
    }
}
