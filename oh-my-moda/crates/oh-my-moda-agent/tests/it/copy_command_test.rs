//! `/copy [N]` 經 slash 分派的整合測試（REQ-095 AC-095-01／02；SA-095）。
//! 只驗不需讀 stdin／不碰系統剪貼簿的路徑；選擇器、`w` 寫檔與剪貼簿降級由 copy_command 單元測試覆蓋。
use futures::Stream;
use oh_my_moda_agent::agent::Agent;
use oh_my_moda_agent::history::{HistoryEntry, HistoryRecorder};
use oh_my_moda_config::settings::Settings;
use oh_my_moda_model::traits::{Generation, GenerationChunk, Model};
use serde_json::Value;
use std::pin::Pin;
use std::sync::Arc;

struct MockModel;

#[async_trait::async_trait]
impl Model for MockModel {
    async fn generate(&self, _prompt: &str, _tools: Option<Vec<Value>>) -> Result<Generation, anyhow::Error> {
        Ok(Generation { thinking: Vec::new(), usage: None, text: String::new(), tool_calls: Vec::new() })
    }
    async fn stream(
        &self,
        _prompt: &str,
        _tools: Option<Vec<Value>>,
    ) -> Result<Pin<Box<dyn Stream<Item = Result<GenerationChunk, anyhow::Error>> + Send>>, anyhow::Error> {
        Ok(Box::pin(futures::stream::empty()))
    }
}

fn agent_with(entries: Vec<HistoryEntry>, dir: &std::path::Path) -> Agent {
    let mut agent = Agent::new(Arc::new(MockModel), Arc::new(Settings::default()));
    agent.history_recorder = Some(HistoryRecorder::open(dir.join("s.messages.jsonl"), entries));
    agent
}

fn assistant(text: &str) -> HistoryEntry {
    HistoryEntry::Assistant { thinking: Vec::new(), text: text.into(), usage: None, tool_calls: vec![] }
}

#[tokio::test]
async fn copy_out_of_range_reports_available_count() {
    let dir = tempfile::tempdir().unwrap();
    let entries = vec![
        HistoryEntry::User { text: "q".into() },
        assistant("一"),
        HistoryEntry::ToolResult { tool_call_id: "t".into(), content: "r".into(), is_error: false },
        assistant("二"),
    ];
    let mut agent = agent_with(entries, dir.path());
    let out = agent.handle_slash_command("/copy 99").await.unwrap().unwrap();
    assert!(out.contains("只有 2 則"), "{out}");
    assert!(out.contains("剪貼簿未變更"), "{out}");
    assert_eq!(agent.history_recorder.as_ref().unwrap().snapshot().len(), 4, "transcript 不得被修改");
}

#[tokio::test]
async fn copy_without_responses_and_bad_n() {
    let dir = tempfile::tempdir().unwrap();
    let mut agent = agent_with(vec![HistoryEntry::User { text: "q".into() }], dir.path());
    let out = agent.handle_slash_command("/copy").await.unwrap().unwrap();
    assert!(out.contains("沒有助手回應"), "{out}");
    let out = agent.handle_slash_command("/copy 0").await.unwrap().unwrap();
    assert!(out.starts_with("用法：/copy [N]"), "{out}");
}

#[tokio::test]
async fn help_lists_copy() {
    let dir = tempfile::tempdir().unwrap();
    let mut agent = agent_with(vec![], dir.path());
    let out = agent.handle_slash_command("/help").await.unwrap().unwrap();
    assert!(out.contains("/copy [N]"), "{out}");
}
