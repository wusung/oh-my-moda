//! D-198（REQ-308 FR-308-04）：一個回合的多則使用者訊息在 Anthropic 與 OpenAI 相容端點都是
//! 獨立的文字區塊，會話紀錄各存一則。
use futures::Stream;
use oh_my_moda_agent::history::{read_history, HistoryEntry, HistoryRecorder};
use oh_my_moda_agent::Agent;
use oh_my_moda_model::traits::{Generation, GenerationChunk, Model};
use serde_json::{json, Value};
use std::pin::Pin;
use std::sync::{Arc, Mutex};

/// 記下 agent 交給模型層的訊息。
struct Capture(Arc<Mutex<Vec<String>>>);

#[async_trait::async_trait]
impl Model for Capture {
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
}

#[tokio::test]
async fn each_message_is_recorded_and_sent_separately() {
    crate::isolated::isolated!();
    let dir = tempfile::tempdir().unwrap();
    // SAFETY: 子行程只執行這一個測試，沒有其他執行緒讀寫環境變數。
    unsafe {
        std::env::set_var("HOME", dir.path());
        std::env::set_var("OMMD_MEMORY_DIR", dir.path().join("memory"));
    }
    let path = dir.path().join("s.messages.jsonl");
    let sent = Arc::new(Mutex::new(Vec::new()));
    let mut agent = Agent::new(Arc::new(Capture(sent.clone())), Arc::new(Default::default()));
    agent.history_recorder = Some(HistoryRecorder::open(path.clone(), Vec::new()));
    agent.run("first".into(), None).await.unwrap();
    agent.run_messages(vec!["m1".into(), "m2".into()], None).await.unwrap();

    let messages: Value = serde_json::from_str(&sent.lock().unwrap()[1]).unwrap();
    let tail: Vec<Value> = messages.as_array().unwrap().iter().rev().take(4).rev().cloned().collect();
    let message = |role: &str, content: &str| json!({ "role": role, "content": content });
    assert_eq!(tail, [message("user", "first"), message("assistant", "ok"), message("user", "m1"), message("user", "m2")]);

    let users: Vec<String> = read_history(&path)
        .unwrap()
        .into_iter()
        .filter_map(|e| if let HistoryEntry::User { text } = e { Some(text) } else { None })
        .collect();
    assert_eq!(users, ["first", "m1", "m2"]);
}
