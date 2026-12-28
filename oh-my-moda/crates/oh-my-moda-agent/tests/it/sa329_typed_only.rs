//! SA-329（REQ-301 FR-301-09）：只展開使用者寫的 `@路徑`；模型產生的提示不展開。
use futures::Stream;
use oh_my_moda_agent::Agent;
use oh_my_moda_model::traits::{Generation, GenerationChunk, Model};
use serde_json::Value;
use std::pin::Pin;
use std::sync::{Arc, Mutex};

/// 記下收到的請求。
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
async fn generated_prompts_do_not_read_files() {
    let dir = tempfile::tempdir().unwrap();
    crate::isolated::isolated!();
    // SAFETY: 會改環境變數的測試以 `isolated!()` 在子行程執行，行程內沒有其他測試讀寫環境變數。
    unsafe {
        std::env::set_var("HOME", dir.path());
        std::env::set_var("OMMD_MEMORY_DIR", dir.path().join("memory"));
    }
    let file = dir.path().join("a.txt");
    std::fs::write(&file, "alpha body").unwrap();
    let prompt = format!("see @{}", file.display());
    let sent = Arc::new(Mutex::new(Vec::new()));
    let agent = Agent::new(Arc::new(Capture(sent.clone())), Arc::new(Default::default()));

    agent.run_prompts(vec![prompt.clone()], None, false).await.unwrap();
    agent.run(prompt.clone(), None).await.unwrap();
    agent.run_prompts(vec![prompt], None, true).await.unwrap();
    let attached: Vec<bool> = sent.lock().unwrap().iter().map(|request| request.contains("alpha body")).collect();
    assert_eq!(attached, [false, false, true]);
}
