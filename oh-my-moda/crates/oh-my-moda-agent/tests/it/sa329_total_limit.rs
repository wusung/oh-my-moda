//! SA-329（REQ-301 FR-301-13）：引用的檔案超過模型的上下文上限時，不送請求，也不寫入會話。
use futures::Stream;
use oh_my_moda_agent::Agent;
use oh_my_moda_agent::history::{HistoryEntry, HistoryRecorder, read_history};
use oh_my_moda_model::traits::{Generation, GenerationChunk, Model};
use serde_json::Value;
use std::pin::Pin;
use std::sync::{Arc, Mutex};

/// 上下文上限 100,000 tokens；記下收到的請求。
struct Small(Arc<Mutex<Vec<String>>>);

#[async_trait::async_trait]
impl Model for Small {
    async fn generate(&self, prompt: &str, _tools: Option<Vec<Value>>) -> Result<Generation, anyhow::Error> {
        self.0.lock().unwrap().push(prompt.to_string());
        Ok(Generation { thinking: Vec::new(), usage: None, text: "ok".into(), tool_calls: Vec::new() })
    }

    async fn stream(
        &self,
        _prompt: &str,
        _tools: Option<Vec<Value>>,
    ) -> anyhow::Result<Pin<Box<dyn Stream<Item = anyhow::Result<GenerationChunk>> + Send>>> {
        anyhow::bail!("this test does not stream")
    }

    async fn context_window(&self) -> Option<u32> {
        Some(100_000)
    }
}

#[tokio::test]
async fn too_many_files_are_refused_before_anything_is_recorded() {
    crate::isolated::isolated!();
    let dir = tempfile::tempdir().unwrap();
    // SAFETY: 會改環境變數的測試以 `isolated!()` 在子行程執行，行程內沒有其他測試讀寫環境變數。
    unsafe {
        std::env::set_var("HOME", dir.path());
        std::env::set_var("OMMD_MEMORY_DIR", dir.path().join("memory"));
    }
    // 每個檔案約 15,000 tokens，單獨都在 Read 的上限之內。
    let mut mentions = Vec::new();
    for n in 0..10 {
        let file = dir.path().join(format!("f{n}"));
        std::fs::write(&file, "word ".repeat(12_000)).unwrap();
        mentions.push(format!("@{}", file.display()));
    }
    let path = dir.path().join("s.messages.jsonl");
    let sent = Arc::new(Mutex::new(Vec::new()));
    let mut agent = Agent::new(Arc::new(Small(sent.clone())), Arc::new(Default::default()));
    agent.history_recorder = Some(HistoryRecorder::open(path.clone(), Vec::new()));

    let error = agent.run_messages(vec![mentions.join(" ")], None).await.unwrap_err();
    assert!(error.to_string().starts_with("Prompt is too long"), "{error}");
    assert!(sent.lock().unwrap().is_empty());

    agent.run_messages(vec![mentions[0].clone()], None).await.unwrap();
    assert_eq!(sent.lock().unwrap().len(), 1);
    let entries = read_history(&path).unwrap();
    assert!(matches!(&entries[0], HistoryEntry::User { text } if *text == mentions[0]), "{:?}", entries[0]);
    assert!(matches!(&entries[1], HistoryEntry::Injected { text } if text.contains("word word")));
}
