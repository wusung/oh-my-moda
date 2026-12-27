//! D-038：tool_result 的 `is_error` 只由結構化結果決定（工具回 Err、Bash 非 0 結束碼、
//! 權限／hook 拒絕），不再以輸出字串含 "Error"／"error:" 猜測（對標 Claude Code）。
//! 同時涵蓋 `run`（stream-json 事件）與 `run_streaming`（callback 前綴）兩條路徑。

use async_trait::async_trait;
use futures::Stream;
use oh_my_moda_agent::AgenticLoop;
use oh_my_moda_agent::tool::{BashTool, Tool};
use oh_my_moda_config::settings::{PermissionMode, PermissionPrompts, Settings};
use oh_my_moda_model::traits::{Generation, GenerationChunk, Model, ToolCall};
use serde_json::{Value, json};
use std::any::Any;
use std::collections::HashMap;
use std::pin::Pin;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use crate::tool;

/// 第一輪回一個 bash 工具呼叫，第二輪回最終答案。
struct OneToolCallModel {
    command: String,
    calls: AtomicUsize,
}

#[async_trait]
impl Model for OneToolCallModel {
    async fn generate(&self, _prompt: &str, _tools: Option<Vec<Value>>) -> anyhow::Result<Generation> {
        let tool_calls = if self.calls.fetch_add(1, Ordering::SeqCst) == 0 {
            vec![ToolCall { id: "call_1".to_string(), name: "bash".to_string(), args: json!({"command": self.command}) }]
        } else {
            Vec::new()
        };
        Ok(Generation { thinking: Vec::new(), usage: None, text: "ok".to_string(), tool_calls })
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

/// 回固定結果的假工具（名稱 bash，讓權限規則可套用）。
struct FixedTool {
    result: Result<Value, String>,
}

#[async_trait]
impl Tool for FixedTool {
    fn name(&self) -> String {  "bash".to_string() }
    fn description(&self) -> String {  "fixed result".to_string() }
    fn input_schema(&self) -> Value {
        json!({"type": "object", "properties": {"command": {"type": "string"}}, "required": ["command"]})
    }
    async fn invoke(&self, _args: Value) -> anyhow::Result<Value> {
        self.result.clone().map_err(|e| anyhow::anyhow!(e))
    }
    fn as_any(&self) -> &(dyn Any + 'static) { self }
}

fn settings_with(mode: PermissionMode, deny: &[&str]) -> Settings {
    let mut settings = Settings::default();
    settings.permissions.mode = mode;
    settings.permissions.prompts = PermissionPrompts::Auto;
    settings.permissions.deny = deny.iter().map(|s| s.to_string()).collect();
    settings
}

fn bypass() -> Settings {
    settings_with(PermissionMode::BypassPermissions, &[])
}

fn new_loop(tool: Arc<dyn Tool>, command: &str, settings: Settings) -> AgenticLoop {
    let mut tools: HashMap<String, Arc<dyn Tool>> = HashMap::new();
    tools.insert("bash".to_string(), tool);
    let model = Arc::new(OneToolCallModel { command: command.to_string(), calls: AtomicUsize::new(0) });
    let mut loop_ = AgenticLoop::new(model, tools, Arc::new(settings));
    loop_.render_tool_events = false;
    loop_
}

/// `run` 路徑：回傳唯一一個 tool_result 事件。
async fn run_result(tool: Arc<dyn Tool>, command: &str, settings: Settings) -> Value {
    let mut loop_ = new_loop(tool, command, settings);
    let events = Arc::new(Mutex::new(Vec::new()));
    let sink = events.clone();
    loop_.event_sink = Some(Box::new(move |ev: Value| sink.lock().unwrap().push(ev)));
    loop_.run("go".to_string(), None).await.expect("loop must finish");
    let results: Vec<Value> = events
        .lock()
        .unwrap()
        .iter()
        .filter(|ev| ev["type"] == "user" && ev["message"]["content"][0]["type"] == "tool_result")
        .map(|ev| ev["message"]["content"][0].clone())
        .collect();
    assert_eq!(results.len(), 1, "expected exactly one tool_result event: {results:?}");
    results[0].clone()
}

/// `run_streaming` 路徑：回傳工具結果 callback 是否帶錯誤前綴。
async fn streaming_is_error(tool: Arc<dyn Tool>, command: &str, settings: Settings) -> bool {
    let mut loop_ = new_loop(tool, command, settings);
    let chunks = Arc::new(Mutex::new(Vec::<String>::new()));
    let sink = chunks.clone();
    loop_
        .run_streaming("go".to_string(), None, move |s: String| {
            let sink = sink.clone();
            Box::pin(async move { sink.lock().unwrap().push(s) })
        })
        .await
        .expect("loop must finish");
    let chunks = chunks.lock().unwrap();
    let tool_chunks: Vec<&String> = chunks
        .iter()
        .filter(|c| c.starts_with("\x00TOOL_CALL_ERROR:") || c.starts_with("\x00TOOL_CALL_ID:"))
        .collect();
    assert_eq!(tool_chunks.len(), 1, "expected exactly one tool result chunk: {chunks:?}");
    tool_chunks[0].starts_with("\x00TOOL_CALL_ERROR:")
}

fn fixed(result: Result<Value, &str>) -> Arc<dyn Tool> {
    Arc::new(FixedTool { result: result.map_err(str::to_string) })
}

// (a) 成功輸出含 "Error"／"error:" → is_error=false
#[tokio::test]
async fn d038_success_output_containing_error_text_is_not_error() {
    let tool = || fixed(Ok(json!({"content": "Error: line from a log file\nerror: grep hit"})));
    let r = run_result(tool(), "cat log", bypass()).await;
    assert_eq!(r["is_error"], json!(false), "success output mentioning Error must not be is_error: {r}");
    assert!(!streaming_is_error(tool(), "cat log", bypass()).await, "run_streaming must not flag success output");
}

#[tokio::test]
async fn d038_bash_exit_zero_printing_error_is_not_error() {
    let cmd = "echo 'Error: not really'; echo 'error: still fine' >&2";
    let r = run_result(Arc::new(BashTool::new()), cmd, bypass()).await;
    assert_eq!(r["is_error"], json!(false), "bash exit 0 must not be is_error: {r}");
    assert!(!streaming_is_error(Arc::new(BashTool::new()), cmd, bypass()).await);
}

// (b) Bash exit 1 → is_error=true
#[tokio::test]
async fn d038_bash_nonzero_exit_is_error() {
    let r = run_result(Arc::new(BashTool::new()), "exit 1", bypass()).await;
    assert_eq!(r["is_error"], json!(true), "bash exit 1 must be is_error: {r}");
    assert!(streaming_is_error(Arc::new(BashTool::new()), "exit 1", bypass()).await);
}

// (c) 工具回 Err → is_error=true
#[tokio::test]
async fn d038_tool_err_is_error() {
    let r = run_result(fixed(Err("boom")), "x", bypass()).await;
    assert_eq!(r["is_error"], json!(true), "tool Err must be is_error: {r}");
    assert!(streaming_is_error(fixed(Err("boom")), "x", bypass()).await);
}

// (d) 權限拒絕 → is_error=true（D-035 不回歸）
#[tokio::test]
async fn d038_permission_deny_is_error() {
    let deny = || settings_with(PermissionMode::BypassPermissions, &["Bash(*)"]);
    let r = run_result(fixed(Ok(json!({"ok": true}))), "x", deny()).await;
    assert_eq!(r["is_error"], json!(true), "settings deny must be is_error: {r}");
    assert!(streaming_is_error(fixed(Ok(json!({"ok": true}))), "x", deny()).await);
}
