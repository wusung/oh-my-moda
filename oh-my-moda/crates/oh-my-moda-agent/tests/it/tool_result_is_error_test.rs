//! D-035：工具因權限或 hook 被拒絕（未執行）時，stream-json 的 `tool_result` 事件
//! 與送回模型的 tool_result 一律 `is_error: true`（對標 Claude Code）；成功執行維持 false。

use async_trait::async_trait;
use futures::Stream;
use oh_my_moda_agent::AgenticLoop;
use oh_my_moda_agent::tool::Tool;
use oh_my_moda_config::settings::{HookCommand, HookMatcher, PermissionMode, PermissionPrompts, Settings};
use oh_my_moda_model::traits::{Generation, GenerationChunk, Model, ToolCall};
use serde_json::{Value, json};
use std::any::Any;
use std::collections::HashMap;
use std::pin::Pin;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use crate::tool;

/// 第一輪回一個工具呼叫，第二輪回最終答案。
struct OneToolCallModel {
    tool_name: String,
    calls: AtomicUsize,
}

#[async_trait]
impl Model for OneToolCallModel {
    async fn generate(&self, _prompt: &str, _tools: Option<Vec<Value>>) -> anyhow::Result<Generation> {
        let tool_calls = if self.calls.fetch_add(1, Ordering::SeqCst) == 0 {
            vec![ToolCall { id: "call_1".to_string(), name: self.tool_name.clone(), args: json!({"command": "touch x"}) }]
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

/// 計數工具：被執行就 +1，回傳成功結果。
struct CountingTool {
    calls: Arc<AtomicUsize>,
}

#[async_trait]
impl Tool for CountingTool {
    fn name(&self) -> String {  "bash".to_string() }
    fn description(&self) -> String {  "counts invocations".to_string() }
    fn input_schema(&self) -> Value {
        json!({"type": "object", "properties": {"command": {"type": "string"}}, "required": ["command"]})
    }
    async fn invoke(&self, _args: Value) -> anyhow::Result<Value> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        Ok(json!({"ok": true}))
    }
    fn as_any(&self) -> &(dyn Any + 'static) { self }
}

/// 跑一輪，回傳 (tool_result 事件清單, 工具實際執行次數)。
async fn run_and_collect(tool_name: &str, settings: Settings) -> (Vec<Value>, usize) {
    let calls = Arc::new(AtomicUsize::new(0));
    let mut tools: HashMap<String, Arc<dyn Tool>> = HashMap::new();
    tools.insert(tool_name.to_string(), Arc::new(CountingTool { calls: calls.clone() }));
    let model = Arc::new(OneToolCallModel { tool_name: tool_name.to_string(), calls: AtomicUsize::new(0) });
    let mut loop_ = AgenticLoop::new(model, tools, Arc::new(settings));
    loop_.render_tool_events = false;
    let events = Arc::new(Mutex::new(Vec::new()));
    let sink = events.clone();
    loop_.event_sink = Some(Box::new(move |ev: Value| sink.lock().unwrap().push(ev)));
    loop_.run("go".to_string(), None).await.expect("loop must continue after a denial");
    let results = events
        .lock()
        .unwrap()
        .iter()
        .filter(|ev| ev["type"] == "user" && ev["message"]["content"][0]["type"] == "tool_result")
        .map(|ev| ev["message"]["content"][0].clone())
        .collect();
    (results, calls.load(Ordering::SeqCst))
}

fn base_settings(mode: PermissionMode, prompts: PermissionPrompts) -> Settings {
    let mut settings = Settings::default();
    settings.permissions.mode = mode;
    settings.permissions.prompts = prompts;
    settings
}

fn only_result(results: &[Value]) -> &Value {
    assert_eq!(results.len(), 1, "expected exactly one tool_result event: {results:?}");
    &results[0]
}

#[tokio::test]
async fn settings_deny_builtin_tool_result_is_error() {
    let mut settings = base_settings(PermissionMode::BypassPermissions, PermissionPrompts::Auto);
    settings.permissions.deny = vec!["Bash(*)".to_string()];
    let (results, calls) = run_and_collect("bash", settings).await;
    let r = only_result(&results);
    assert_eq!(calls, 0, "denied tool must not execute");
    assert_eq!(r["is_error"], json!(true), "settings deny must mark is_error: {r}");
    assert!(r["content"].as_str().unwrap().contains("denied by settings"), "message text unchanged: {r}");
}

#[tokio::test]
async fn settings_deny_mcp_tool_result_is_error() {
    let mut settings = base_settings(PermissionMode::BypassPermissions, PermissionPrompts::Auto);
    settings.permissions.deny = vec!["mcp__srv__echo".to_string()];
    let (results, calls) = run_and_collect("mcp__srv__echo", settings).await;
    let r = only_result(&results);
    assert_eq!(calls, 0, "denied MCP tool must not execute");
    assert_eq!(r["is_error"], json!(true), "MCP deny must mark is_error: {r}");
}

#[tokio::test]
async fn hook_deny_tool_result_is_error() {
    let mut settings = base_settings(PermissionMode::DontAsk, PermissionPrompts::Deny);
    settings.permissions.allow = vec!["Bash(*)".to_string()];
    settings.hooks.hooks.insert(
        "PreToolUse".to_string(),
        vec![HookMatcher {
            matcher: "*".to_string(),
            hooks: vec![HookCommand { kind: "command".to_string(), command: "echo blocked >&2; exit 2".to_string(), ..Default::default() }],
        }],
    );
    let (results, calls) = run_and_collect("bash", settings).await;
    let r = only_result(&results);
    assert_eq!(calls, 0, "hook-denied tool must not execute");
    assert_eq!(r["is_error"], json!(true), "hook deny must mark is_error: {r}");
    assert!(r["content"].as_str().unwrap().starts_with("Hook denied tool bash"), "message text unchanged: {r}");
}

/// D-112（AC-004-05 b）：PreToolUse hook 逾時不阻擋，工具照常執行。
#[tokio::test]
async fn timed_out_hook_does_not_block_tool() {
    let mut settings = base_settings(PermissionMode::BypassPermissions, PermissionPrompts::Auto);
    settings.hooks = serde_json::from_value(json!({
        "PreToolUse": [{"hooks": [{"type": "command", "command": "sleep 5; exit 2", "timeout": 1}]}]
    }))
    .unwrap();
    let start = std::time::Instant::now();
    let (results, calls) = run_and_collect("bash", settings).await;
    assert!(start.elapsed() < std::time::Duration::from_secs(4), "{:?}", start.elapsed());
    assert_eq!(calls, 1, "tool must execute after the hook timed out");
    assert_eq!(only_result(&results)["is_error"], json!(false));
}

#[tokio::test]
async fn non_interactive_ask_default_deny_tool_result_is_error() {
    // `--permission-prompts none`（舊值 deny）：需要詢問的呼叫直接拒絕（REQ-043 P3 訊息）。
    let settings = base_settings(PermissionMode::Manual, PermissionPrompts::Deny);
    let (results, calls) = run_and_collect("bash", settings).await;
    let r = only_result(&results);
    assert_eq!(calls, 0, "ask-denied tool must not execute");
    assert_eq!(r["is_error"], json!(true), "ask default deny must mark is_error: {r}");
    assert!(r["content"].as_str().unwrap().contains("denied automatically"), "none denial text: {r}");
}

#[tokio::test]
async fn successful_tool_result_is_not_error() {
    let settings = base_settings(PermissionMode::BypassPermissions, PermissionPrompts::Auto);
    let (results, calls) = run_and_collect("bash", settings).await;
    let r = only_result(&results);
    assert_eq!(calls, 1, "allowed tool must execute");
    assert_eq!(r["is_error"], json!(false), "successful tool must keep is_error false: {r}");
}
