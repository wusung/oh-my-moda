//! D-048：模型回應 text 與 tool_calls 都空時，agentic loop 不得當成最終答案靜默結束，
//! 要以錯誤結束回合（`-p` 模式因此非零結束碼），錯誤帶 stop_reason、不重試；
//! session transcript 的 assistant 行附 stop_reason／usage（lead 補充裁決）。

use async_trait::async_trait;
use futures::Stream;
use oh_my_moda_agent::AgenticLoop;
use oh_my_moda_agent::history::{HistoryEntry, HistoryRecorder};
use oh_my_moda_agent::tool::Tool;
use oh_my_moda_config::settings::Settings;
use oh_my_moda_model::StopReason;
use oh_my_moda_model::traits::{Generation, GenerationChunk, Model, ToolCall, Usage};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use crate::tool;

/// 依序回 `responses`。
struct ScriptModel {
    responses: Vec<Generation>,
    calls: AtomicUsize,
}

#[async_trait]
impl Model for ScriptModel {
    async fn generate(&self, _prompt: &str, _tools: Option<Vec<Value>>) -> anyhow::Result<Generation> {
        let i = self.calls.fetch_add(1, Ordering::SeqCst);
        Ok(self.responses[i.min(self.responses.len() - 1)].clone())
    }

    async fn stream(
        &self,
        prompt: &str,
        tools: Option<Vec<Value>>,
    ) -> anyhow::Result<Pin<Box<dyn Stream<Item = anyhow::Result<GenerationChunk>> + Send>>> {
        let g = self.generate(prompt, tools).await?;
        Ok(Box::pin(futures::stream::once(async move {
            Ok(GenerationChunk { thinking: None, text: Some(g.text), tool_calls: Some(g.tool_calls) })
        })))
    }
}

fn gen_text(text: &str) -> Generation {
    Generation { thinking: Vec::new(), usage: None, text: text.to_string(), tool_calls: Vec::new() }
}

fn new_loop(responses: Vec<Generation>) -> AgenticLoop {
    let model = Arc::new(ScriptModel { responses, calls: AtomicUsize::new(0) });
    let tools: HashMap<String, Arc<dyn Tool>> = HashMap::new();
    let mut loop_ = AgenticLoop::new(model, tools, Arc::new(Settings::default()));
    loop_.render_tool_events = false;
    loop_
}

#[tokio::test]
async fn d_empty_response_ends_run_with_error() {
    let mut loop_ = new_loop(vec![gen_text("")]);
    let err = loop_.run("hi".to_string(), None).await.expect_err("empty response must be an error");
    assert!(err.to_string().contains("model returned an empty response"), "error: {err}");
}

#[tokio::test]
async fn d_whitespace_only_response_ends_run_with_error() {
    let mut loop_ = new_loop(vec![gen_text(" \n")]);
    assert!(loop_.run("hi".to_string(), None).await.is_err());
}

#[tokio::test]
async fn d_empty_response_in_run_streaming_is_error() {
    let mut loop_ = new_loop(vec![gen_text("")]);
    let result = loop_
        .run_streaming("hi".to_string(), None, |_chunk| Box::pin(async {}))
        .await;
    let err = result.expect_err("empty response must be an error");
    assert!(err.to_string().contains("model returned an empty response"), "error: {err}");
}

#[tokio::test]
async fn e_non_empty_response_still_final_answer() {
    let mut loop_ = new_loop(vec![gen_text("done")]);
    assert_eq!(loop_.run("hi".to_string(), None).await.expect("text answer"), "done");
}

#[tokio::test]
async fn e_tool_call_without_text_is_not_empty() {
    let call = Generation {
        thinking: Vec::new(), usage: None,
        text: String::new(),
        tool_calls: vec![ToolCall { id: "c1".into(), name: "missing_tool".into(), args: json!({}) }],
    };
    let mut loop_ = new_loop(vec![call, gen_text("after tool")]);
    assert_eq!(loop_.run("hi".to_string(), None).await.expect("tool turn then answer"), "after tool");
}

fn with_usage(text: &str, stop: StopReason, input: u64, output: u64) -> Generation {
    Generation {
        thinking: Vec::new(), usage: Some(Usage { input_tokens: input, output_tokens: output, stop_reason: Some(stop), ..Usage::default() }),
        text: text.to_string(),
        tool_calls: Vec::new(),
    }
}

#[tokio::test]
async fn d_empty_end_turn_error_carries_stop_reason_and_is_not_retried() {
    let model = Arc::new(ScriptModel {
        responses: vec![with_usage("", StopReason::EndTurn, 720, 0), gen_text("should not be reached")],
        calls: AtomicUsize::new(0),
    });
    let tools: HashMap<String, Arc<dyn Tool>> = HashMap::new();
    let mut loop_ = AgenticLoop::new(model.clone(), tools, Arc::new(Settings::default()));
    loop_.render_tool_events = false;
    let err = loop_.run("hi".to_string(), None).await.expect_err("empty").to_string();
    assert!(err.contains("stop_reason=end_turn"), "error: {err}");
    assert!(err.contains("input_tokens=720"), "error: {err}");
    assert_eq!(model.calls.load(Ordering::SeqCst), 1, "empty response is not retried");
}

#[tokio::test]
async fn transcript_assistant_line_has_stop_reason_and_usage() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("s.messages.jsonl");
    let mut loop_ = new_loop(vec![with_usage("done", StopReason::EndTurn, 12, 3)]);
    loop_.history_recorder = Some(HistoryRecorder::open(path.clone(), Vec::new()));
    loop_.run("hi".to_string(), None).await.expect("answer");
    let lines: Vec<Value> = std::fs::read_to_string(&path)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    let assistant = lines.iter().find(|l| l["type"] == "assistant").expect("assistant line");
    assert_eq!(assistant["stop_reason"], "end_turn");
    assert_eq!(assistant["usage"]["input_tokens"], 12);
    assert_eq!(assistant["usage"]["output_tokens"], 3);
    // 附加欄位不影響讀回（resume）。
    let entries = oh_my_moda_agent::history::read_history(&path).unwrap();
    assert!(entries.iter().any(|e| matches!(e, HistoryEntry::Assistant { text, .. } if text == "done")));
}
