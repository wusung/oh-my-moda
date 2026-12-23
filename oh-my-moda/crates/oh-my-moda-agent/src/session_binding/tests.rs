use super::*;
use async_trait::async_trait;
use futures::stream::Stream;
use oh_my_moda_config::settings::Settings;
use oh_my_moda_model::traits::{Generation, GenerationChunk, Model};
use serde_json::Value;
use std::io::Write;
use std::pin::Pin;

struct NoModel;

#[async_trait]
impl Model for NoModel {
    async fn generate(&self, _: &str, _: Option<Vec<Value>>) -> anyhow::Result<Generation> {
        anyhow::bail!("not used")
    }

    async fn stream(
        &self,
        _: &str,
        _: Option<Vec<Value>>,
    ) -> anyhow::Result<Pin<Box<dyn Stream<Item = anyhow::Result<GenerationChunk>> + Send>>> {
        anyhow::bail!("not used")
    }
}

/// SA-314：`/clear` 等解除綁定後，存檔不再寫進前一段會話，也不能免核准讀取它的存檔。
#[test]
fn unbind_session_detaches_saved_tool_output() {
    let sessions = tempfile::tempdir().unwrap();
    let id = Uuid::new_v4();
    let mut agent = Agent::new(Arc::new(NoModel), Arc::new(Settings::default()));
    agent.bind_session(sessions.path().to_path_buf(), &id);
    let old = agent.tool_results.save("bash", |f| f.write_all(b"old")).unwrap();
    assert!(old.starts_with(sessions.path().join(id.to_string())));
    assert!(agent.tool_results.contains_file(&old, sessions.path()));

    agent.unbind_session();
    assert!(!agent.tool_results.contains_file(&old, sessions.path()));
    let new = agent.tool_results.save("bash", |f| f.write_all(b"new")).unwrap();
    assert!(!new.starts_with(sessions.path()));
    assert!(old.exists(), "前一段會話的存檔要保留給 /resume");
}
