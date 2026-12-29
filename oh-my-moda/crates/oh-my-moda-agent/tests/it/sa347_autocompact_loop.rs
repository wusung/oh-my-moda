//! SA-347（REQ-310 批次 2a，FR-310-04～07、裁決 2、3）：自動壓縮在 `run_streaming` 路徑上的行為。
//! 窗口取不到時以 128,000 計，門檻為 95,000（FR-310-07）。對照組：同一套腳本，用量低於門檻時不送摘要請求。

use async_trait::async_trait;
use futures::Stream;
use oh_my_moda_agent::history::{HistoryEntry, HistoryRecorder};
use oh_my_moda_agent::AgenticLoop;
use oh_my_moda_config::settings::{PermissionMode, PermissionPrompts, Settings};
use oh_my_moda_model::traits::{Generation, GenerationChunk, Model, Usage};
use serde_json::Value;
use std::collections::{HashMap, VecDeque};
use std::pin::Pin;
use std::sync::{Arc, Mutex};

const FIRST_TURN: &str = "MARK-FIRST-TURN-QUESTION";

/// 依序回傳腳本中的回覆，並記錄每次收到的完整提示。
struct ScriptedModel {
    script: Mutex<VecDeque<Generation>>,
    prompts: Mutex<Vec<String>>,
}

impl ScriptedModel {
    fn new(script: Vec<Generation>) -> Arc<Self> {
        Arc::new(Self { script: Mutex::new(script.into()), prompts: Mutex::new(Vec::new()) })
    }

    fn prompts(&self) -> Vec<String> {
        self.prompts.lock().unwrap().clone()
    }
}

#[async_trait]
impl Model for ScriptedModel {
    async fn generate(&self, prompt: &str, _tools: Option<Vec<Value>>) -> anyhow::Result<Generation> {
        self.prompts.lock().unwrap().push(prompt.to_string());
        Ok(self.script.lock().unwrap().pop_front().unwrap_or_else(|| reply("done", None)))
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

fn reply(text: &str, usage: Option<Usage>) -> Generation {
    Generation { thinking: Vec::new(), usage, text: text.to_string(), tool_calls: Vec::new() }
}

fn usage(input: u64) -> Usage {
    Usage { input_tokens: input, output_tokens: 1, ..Default::default() }
}

fn settings() -> Arc<Settings> {
    let mut s = Settings::default();
    s.permissions.mode = PermissionMode::BypassPermissions;
    s.permissions.prompts = PermissionPrompts::Deny;
    Arc::new(s)
}

/// 先前回合留下的紀錄（最後一則 assistant 回報 `prior_input` 輸入 token），再以 `run_streaming` 送出新回合。
async fn run_next_turn(prior_input: u64, script: Vec<Generation>) -> (Arc<ScriptedModel>, HistoryRecorder, tempfile::TempDir) {
    let dir = tempfile::tempdir().expect("tempdir");
    let prior = vec![
        HistoryEntry::User { text: FIRST_TURN.to_string() },
        HistoryEntry::Assistant { text: "A1".to_string(), usage: Some(usage(prior_input)), tool_calls: Vec::new(), thinking: Vec::new() },
    ];
    let recorder = HistoryRecorder::open(dir.path().join("s.messages.jsonl"), prior);
    let model = ScriptedModel::new(script);
    let mut loop_ = AgenticLoop::new(model.clone(), HashMap::new(), settings());
    loop_.render_tool_events = false;
    loop_.history_recorder = Some(recorder.clone());
    loop_.run_streaming("go".to_string(), None, |_| Box::pin(async {})).await.expect("run_streaming");
    (model, recorder, dir)
}

#[tokio::test]
async fn streaming_turn_summarizes_then_continues_with_summary_only() {
    // 先前用量 96,000 + 新訊息 → 達 95,000 → 摘要請求，再以摘要接續送出主請求。
    let (model, recorder, _dir) = run_next_turn(96_000, vec![reply("<summary>SUMMARY-STREAM</summary>", Some(usage(500))), reply("done", None)]).await;
    let prompts = model.prompts();
    assert_eq!(prompts.len(), 2, "one summary request and one main request, got {}", prompts.len());
    assert!(prompts[0].contains("<summary>") && prompts[0].contains(FIRST_TURN), "summary request carries the full history");
    assert!(prompts[1].contains("SUMMARY-STREAM"), "main request carries the summary");
    assert!(!prompts[1].contains(FIRST_TURN), "original first turn must not be sent after compaction");
    assert!(prompts[1].contains("go"), "the new prompt is kept verbatim after the summary");
    assert!(recorder.compaction_state().summary.is_some(), "compaction committed to the session record");
}

#[tokio::test]
async fn streaming_turn_below_threshold_sends_no_summary_request() {
    // 對照組：用量 1,000 遠低於 95,000 → 只有主請求，且不寫入壓縮紀錄。
    let (model, recorder, _dir) = run_next_turn(1_000, vec![reply("done", None)]).await;
    let prompts = model.prompts();
    assert_eq!(prompts.len(), 1, "no summary request expected");
    assert!(prompts[0].contains("go"), "the new prompt is sent as usual");
    assert!(recorder.compaction_state().summary.is_none());
}
