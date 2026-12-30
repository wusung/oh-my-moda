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
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use tempfile::tempdir;

struct CounterState { calls: usize, done: bool, ran: PathBuf }
struct Counter(Arc<Mutex<CounterState>>);

#[async_trait]
impl Model for Counter {
    async fn generate(&self, _: &str, _: Option<Vec<Value>>) -> anyhow::Result<Generation> {
        let mut s = self.0.lock().unwrap();
        s.calls += 1;
        let call = if !s.done {
            s.done = true;
            // 工具是否真的執行：touch 一個暫存檔，呼叫端事後檢查。
            let _ = std::process::Command::new("touch").arg(&s.ran).status();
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

/// PreToolUse hook 輸出：只接受 `approve`/`block` 做為 `permissionDecision`。
fn deny_output() -> String {
    r#"{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"deny","permissionDecisionReason":"R"},"continue":false,"stopReason":"SR"}"#.into()
}
fn deny_no_continue() -> String {
    r#"{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"deny","permissionDecisionReason":"R"}}"#.into()
}
fn continue_false_only() -> String {
    r#"{"continue":false,"stopReason":"SR"}"#.into()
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

async fn run_once(streaming: bool, output: &str, ran: &PathBuf) -> (usize, bool) {
    let state = Arc::new(Mutex::new(CounterState { calls: 0, done: false, ran: ran.clone() }));
    let tools: HashMap<String, Arc<dyn Tool>> = HashMap::from([("Bash".into(), Arc::new(BashTool::new()) as Arc<dyn Tool>)]);
    let mut agent = AgenticLoop::new(Arc::new(Counter(state.clone())), tools, Arc::new(settings_with_hook(output)));
    if streaming {
        agent.run_streaming("go".into(), None, |_| Box::pin(async {})).await.unwrap();
    } else {
        agent.run("go".into(), None).await.unwrap();
    }
    let calls = state.lock().unwrap().calls;
    (calls, ran.exists())
}

/// `deny`＋`continue: false`：工具不執行，回合結束，模型只請求一次（run 與 streaming 都一樣）。
#[tokio::test]
async fn deny_with_continue_false_ends_turn_after_one_request() {
    crate::isolated::isolated!();
    let dir = tempdir().unwrap();
    let ran = dir.path().join("ran");
    for streaming in [false, true] {
        let (calls, existed) = run_once(streaming, &deny_output(), &ran).await;
        assert_eq!((calls, existed), (1, false), "streaming={streaming}: deny+continue:false 應在一個請求後結束且不執行工具");
    }
}

/// 只有 `continue: false`：工具執行，回合結束，模型只請求一次（run 與 streaming 都一樣）。
#[tokio::test]
async fn continue_false_ends_turn_after_one_request() {
    crate::isolated::isolated!();
    let dir = tempdir().unwrap();
    let ran = dir.path().join("ran");
    for streaming in [false, true] {
        let (calls, existed) = run_once(streaming, &continue_false_only(), &ran).await;
        assert_eq!((calls, existed), (1, true), "streaming={streaming}: continue:false 應在一個請求後結束且執行工具");
    }
}

/// 對照：`deny`、沒有 `continue`，回合不結束，模型會請求第二次，工具不執行。
#[tokio::test]
async fn deny_without_continue_keeps_turn_for_second_request() {
    crate::isolated::isolated!();
    let dir = tempdir().unwrap();
    let ran = dir.path().join("ran");
    for streaming in [false, true] {
        let (calls, existed) = run_once(streaming, &deny_no_continue(), &ran).await;
        assert_eq!((calls, existed), (2, false), "streaming={streaming}: deny 無 continue 應有第二次請求且不執行工具");
    }
}
