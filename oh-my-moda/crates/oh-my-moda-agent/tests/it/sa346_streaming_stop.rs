//! SA-346 批次 1c（規則 8）：`run_streaming`（遠端控制）在 `PreToolUse` 給 `deny`/`allow` 加
//! `continue: false` 時，必須登記結束回合，不再請求模型。`run` 走
//! `process_tool_call()` 登記，兩條路徑都要有效。
//! 測試的 stdin 不是終端，需要詢問的呼叫一律視為拒絕。
#![cfg(unix)]

use async_trait::async_trait;
use futures::Stream;
use oh_my_moda_agent::tool::{BashTool, Tool};
use oh_my_moda_agent::AgenticLoop;
use oh_my_moda_config::settings::{HooksSettings, PermissionMode, Settings};
use oh_my_moda_model::traits::{Generation, GenerationChunk, Model, ToolCall};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::pin::Pin;
use std::sync::{Arc, Mutex};

struct CounterState { calls: usize, done: bool }
struct Counter(Mutex<CounterState>);

#[async_trait]
impl Model for Counter {
    async fn generate(&self, _: &str, _: Option<Vec<Value>>) -> anyhow::Result<Generation> {
        let mut s = self.0.lock().unwrap();
        s.calls += 1;
        let call = if !s.done {
            s.done = true;
            Some(ToolCall { id: "c1".into(), name: "Bash".into(), args: json!({"command": "echo hi"}) })
        } else {
            None
        };
        let text = if call.is_some() { String::new() } else { "done".into() };
        Ok(Generation { thinking: Vec::new(), usage: None, text, tool_calls: call.into_iter().collect() })
    }

    async fn stream(
        &self,
        _: &str,
        _: Option<Vec<Value>>,
    ) -> anyhow::Result<Pin<Box<dyn Stream<Item = anyhow::Result<GenerationChunk>> + Send>>> {
        anyhow::bail!("not used")
    }
}

fn settings_with_hook(output: &str) -> Settings {
    let mut s = Settings::default();
    s.permissions.mode = PermissionMode::BypassPermissions;
    let hs: HooksSettings = serde_json::from_str(&format!(
        r#"{{"PreToolUse": [{{"matcher": "Bash", "hooks": [{{"type": "command", "command": "echo '{output}'"}}]}}]}}"#
    )).unwrap();
    s.hooks = hs;
    s
}

async fn run_once(streaming: bool, output: &str) -> usize {
    let model = Arc::new(Counter(Mutex::new(CounterState { calls: 0, done: false })));
    let model2 = Arc::clone(&model);
    let tools: HashMap<String, Arc<dyn Tool>> = HashMap::from([("Bash".into(), Arc::new(BashTool::new()) as Arc<dyn Tool>)]);
    let mut agent = AgenticLoop::new(model2, tools, Arc::new(settings_with_hook(output)));
    if streaming {
        agent.run_streaming("go".into(), None, |_| Box::pin(async {})).await.unwrap();
    } else {
        agent.run("go".into(), None).await.unwrap();
    }
    model.0.lock().unwrap().calls
}

/// `deny` + `continue: false`：工具不執行，回合結束，模型只請求一次（run 與 streaming 都一樣）。
#[tokio::test]
async fn deny_with_continue_false_ends_turn_after_one_request() {
    crate::isolated::isolated!();
    for streaming in [false, true] {
        let calls = run_once(streaming, r#"{"decision":"deny","reason":"R","continue":false,"stopReason":"SR"}"#).await;
        assert_eq!(calls, 1, "streaming={streaming}: deny+continue:false 應在一個請求後結束");
    }
}

/// `allow` + `continue: false`：工具執行，回合結束，模型只請求一次（run 與 streaming 都一樣）。
#[tokio::test]
async fn allow_with_continue_false_ends_turn_after_one_request() {
    crate::isolated::isolated!();
    for streaming in [false, true] {
        let calls = run_once(streaming, r#"{"continue":false,"stopReason":"SR"}"#).await;
        assert_eq!(calls, 1, "streaming={streaming}: allow+continue:false 應在一個請求後結束");
    }
}

/// 對照：`deny` 但沒有 `continue`，回合不結束，模型會請求第二次。
#[tokio::test]
async fn deny_without_continue_keeps_turn_for_second_request() {
    crate::isolated::isolated!();
    for streaming in [false, true] {
        let calls = run_once(streaming, r#"{"decision":"deny","reason":"R"}"#).await;
        assert_eq!(calls, 2, "streaming={streaming}: deny 無 continue 應有第二次請求");
    }
}
