use super::*;
use super::tests::TestTool;
use async_trait::async_trait;
use futures::Stream;
use oh_my_moda_model::traits::{Generation, Model, ToolCall};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::any::Any;
use oh_my_moda_model::traits::GenerationChunk;

/// D-294：工具執行期間排入的一般訊息，應與工具結果併入同一則 user 請求（FR-308-10）。
#[tokio::test]
async fn test_mid_turn_messages_merged_with_tool_result() {
    let tools = HashMap::from([("test_tool".to_string(), Arc::new(TestTool) as Arc<dyn Tool>)]);
    let mut settings = Settings::default();
    settings.permissions.mode = PermissionMode::BypassPermissions; // 本測試關注 FR-308-10 訊息合併，非權限，移除 DontAsk 對非唯讀工具的預設拒絕
    let settings = Arc::new(settings);
    let prompts = Arc::new(std::sync::Mutex::new(Vec::<String>::new()));
    let prompts_clone = prompts.clone();
    let model = Arc::new(CapturingMidTurnModel {
        seq: AtomicUsize::new(0),
        prompts,
    });
    let mut loop_ = AgenticLoop::new(model, tools, settings);
    loop_.mid_turn_inbox = Some(Arc::new(|| vec!["m1".to_string(), "m2".to_string()]));

    let result = loop_.run("go".to_string(), None).await;
    assert!(result.is_ok(), "run must succeed: {result:?}");

    let ps = prompts_clone.lock().unwrap();
    assert_eq!(ps.len(), 2, "應有兩次模型請求，實際: {ps:?}");
    let second = &ps[1];
    // FR-308-10：m1、m2 與工具結果併入同一則 user 請求（OpenAI 格式中為相鄰 user/tool_result，
    // translate_prompt 會將它們合併成單一 user 訊息）。
    assert!(second.contains("m1"), "第二個請求應含 m1: {second}");
    assert!(second.contains("m2"), "第二個請求應含 m2: {second}");
    assert!(second.contains("Processed: hello"), "第二個請求應含工具結果: {second}");
    // m1、m2 合併為單一 user 訊息（不應出現兩個獨立的 {"role":"user",...m1} 與 {...m2}）。
    let user_count = second.matches(r#"{"content":"（以下是使用者在工作中送來的新訊息"#).count();
    assert_eq!(user_count, 1, "mid-turn 訊息應合併為單一 user 訊息，實際: {second}");
}

/// 捕獲所有模型請求的 prompt，第一次回 tool_call，第二次回 final answer。
struct CapturingMidTurnModel {
    seq: AtomicUsize,
    prompts: Arc<std::sync::Mutex<Vec<String>>>,
}

#[async_trait]
impl Model for CapturingMidTurnModel {
    async fn generate(
        &self,
        prompt: &str,
        _tools: Option<Vec<Value>>,
    ) -> Result<Generation, anyhow::Error> {
        self.prompts.lock().unwrap().push(prompt.to_string());
        let idx = self.seq.fetch_add(1, Ordering::SeqCst);
        if idx == 0 {
            Ok(Generation {
                thinking: Vec::new(),
                usage: None,
                text: "calling tool".to_string(),
                tool_calls: vec![ToolCall {
                    id: "call_1".to_string(),
                    name: "test_tool".to_string(),
                    args: json!({ "input": "hello" }),
                }],
            })
        } else {
            Ok(Generation {
                thinking: Vec::new(),
                usage: None,
                text: "done".to_string(),
                tool_calls: Vec::new(),
            })
        }
    }
    async fn stream(
        &self,
        _prompt: &str,
        _tools: Option<Vec<Value>>,
    ) -> Result<
        Pin<Box<dyn Stream<Item = Result<oh_my_moda_model::traits::GenerationChunk, anyhow::Error>> + Send>>,
        anyhow::Error,
    > {
        Err(anyhow::anyhow!("no stream"))
    }
    fn model_name(&self) -> Option<String> {
        Some("capturing-mid-turn".to_string())
    }
}
