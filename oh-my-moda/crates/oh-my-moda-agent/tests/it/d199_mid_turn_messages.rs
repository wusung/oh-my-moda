//! D-199（REQ-308 FR-308-10、AC-308-11～15）：工具執行期間排入的訊息，在該批工具全部結束後，
//! 隨工具結果送給模型，屬同一個回合；`run` 與 `run_streaming` 結果相同；訊息不改變權限判定。

use async_trait::async_trait;
use futures::Stream;
use oh_my_moda_agent::tool::{FileUse, Tool};
use oh_my_moda_agent::AgenticLoop;
use oh_my_moda_agent::UserMessage;
use oh_my_moda_config::settings::{PermissionMode, PermissionPrompts, Settings};
use oh_my_moda_model::traits::{Generation, GenerationChunk, Model, ToolCall};
use serde_json::{json, Value};
use std::collections::{HashMap, VecDeque};
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use crate::tool;

const MID_TURN_NOTE: &str = "（以下是使用者在工作中送來的新訊息，請在繼續時處理）";

/// 依序回傳腳本中的 generation，並記錄每次收到的完整提示。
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
        Ok(self.script.lock().unwrap().pop_front().unwrap_or_else(|| text("done")))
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

fn text(t: &str) -> Generation {
    Generation { thinking: Vec::new(), usage: None, text: t.to_string(), tool_calls: Vec::new() }
}

fn calls(list: Vec<(&str, &str)>) -> Generation {
    let tool_calls = list
        .into_iter()
        .map(|(name, id)| ToolCall { id: id.to_string(), name: name.to_string(), args: json!({}) })
        .collect();
    Generation { thinking: Vec::new(), usage: None, text: String::new(), tool_calls }
}

/// 執行時先呼叫 `on_run`（模擬工具執行期間使用者送來訊息），再回傳 `ok-<name>`。
struct Probe {
    name: &'static str,
    requires_permission: bool,
    on_run: Arc<dyn Fn() + Send + Sync>,
}

#[async_trait]
impl Tool for Probe {
    fn name(&self) -> String {
        self.name.to_string()
    }
    fn description(&self) -> String {
        format!("probe {}", self.name)
    }
    fn requires_permission(&self) -> bool {
        self.requires_permission
    }
    fn file_use(&self, _args: &Value) -> FileUse {
        FileUse::Undeclared
    }
    async fn invoke(&self, _args: Value) -> anyhow::Result<Value> {
        (self.on_run)();
        Ok(json!(format!("ok-{}", self.name)))
    }
    fn as_any(&self) -> &(dyn std::any::Any + 'static) {
        self
    }
}

/// 測試用的訊息箱：`push` 排入，`drain` 取走（與 CLI 的 `take_mid_turn` 同語意）。
#[derive(Clone, Default)]
struct Inbox(Arc<Mutex<Vec<String>>>);

impl Inbox {
    fn push(&self, m: &str) {
        self.0.lock().unwrap().push(m.to_string());
    }
    fn source(&self) -> oh_my_moda_agent::MidTurnInbox {
        let inner = self.0.clone();
        Arc::new(move || {
            let inner = inner.clone();
            Box::pin(async move {
                std::mem::take(&mut *inner.lock().unwrap())
                    .into_iter()
                    .map(|text| UserMessage { text, contexts: Vec::new() })
                    .collect()
            })
        })
    }
}

fn settings(mode: PermissionMode) -> Arc<Settings> {
    let mut s = Settings::default();
    s.permissions.mode = mode;
    s.permissions.prompts = PermissionPrompts::Deny;
    Arc::new(s)
}

fn build(
    model: Arc<ScriptedModel>,
    probes: Vec<Probe>,
    inbox: Option<&Inbox>,
    mode: PermissionMode,
) -> AgenticLoop {
    let tools: HashMap<String, Arc<dyn Tool>> =
        probes.into_iter().map(|p| (p.name.to_string(), Arc::new(p) as Arc<dyn Tool>)).collect();
    let mut l = AgenticLoop::new(model, tools, settings(mode));
    l.render_tool_events = false;
    l.mid_turn_inbox = inbox.map(Inbox::source);
    l
}

/// 位置：`needle` 在提示中第一次出現的位元組位置；找不到時 panic 並印出提示。
fn pos(prompt: &str, needle: &str) -> usize {
    prompt.find(needle).unwrap_or_else(|| panic!("{needle:?} not in request:\n{prompt}"))
}

/// 兩個工具的同一批：`a` 執行時使用者送出 m1，`b` 執行時送出 m2。
/// 期望第二個請求：ok-a < ok-b < m1 < m2，且只有兩個請求（同一回合）。
fn assert_delivered_after_batch(model: &ScriptedModel) {
    let prompts = model.prompts();
    assert_eq!(prompts.len(), 2, "mid-turn messages must not start a new request/turn");
    let second = &prompts[1];
    let ok_a = pos(second, "ok-a");
    let ok_b = pos(second, "ok-b");
    let m1 = pos(second, "m1");
    let m2 = pos(second, "m2");
    assert!(ok_a < ok_b && ok_b < m1 && m1 < m2, "order wrong:\n{second}");
    assert_eq!(second.matches("m1").count(), 1, "m1 delivered once");
    assert_eq!(second.matches("m2").count(), 1, "m2 delivered once");
}

fn two_tool_batch() -> Vec<Generation> {
    vec![calls(vec![("a", "call_a"), ("b", "call_b")]), text("done")]
}

#[tokio::test]
async fn run_delivers_messages_after_whole_batch_in_same_turn() {
    // AC-308-11、AC-308-13：兩個工具結束後才送出；每個 tool_use 都有 tool_result。
    let inbox = Inbox::default();
    let model = ScriptedModel::new(two_tool_batch());
    let (ib, ib2) = (inbox.clone(), inbox.clone());
    let probes = vec![
        Probe { name: "a", requires_permission: false, on_run: Arc::new(move || ib.push("m1")) },
        Probe { name: "b", requires_permission: false, on_run: Arc::new(move || ib2.push("m2")) },
    ];
    let mut l = build(model.clone(), probes, Some(&inbox), PermissionMode::BypassPermissions);
    let out = l.run("go".to_string(), None).await.expect("run");
    assert_eq!(out, "done");
    assert_delivered_after_batch(&model);
}

#[tokio::test]
async fn run_streaming_delivers_messages_after_whole_batch_in_same_turn() {
    // AC-308-15：串流路徑與 run 相同。
    let inbox = Inbox::default();
    let model = ScriptedModel::new(two_tool_batch());
    let (ib, ib2) = (inbox.clone(), inbox.clone());
    let probes = vec![
        Probe { name: "a", requires_permission: false, on_run: Arc::new(move || ib.push("m1")) },
        Probe { name: "b", requires_permission: false, on_run: Arc::new(move || ib2.push("m2")) },
    ];
    let mut l = build(model.clone(), probes, Some(&inbox), PermissionMode::BypassPermissions);
    l.run_streaming("go".to_string(), None, |_| Box::pin(async {})).await.expect("run_streaming");
    assert_delivered_after_batch(&model);
}

#[tokio::test]
async fn messages_do_not_change_permission_decision() {
    // FR-308-10：訊息不得改變權限判定或成為核准。`y` 排在被拒絕的工具之後：
    // 拒絕結果與沒有訊息時逐則相同，`y` 只以一般使用者訊息出現在其後。
    async fn requests(with_message: bool, streaming: bool) -> Vec<Value> {
        let inbox = Inbox::default();
        if with_message {
            inbox.push("y");
        }
        let model = ScriptedModel::new(vec![calls(vec![("gated", "call_g")]), text("done")]);
        let probes = vec![Probe { name: "gated", requires_permission: true, on_run: Arc::new(|| {}) }];
        let mut l = build(model.clone(), probes, Some(&inbox), PermissionMode::Manual);
        if streaming {
            l.run_streaming("go".to_string(), None, |_| Box::pin(async {})).await.expect("run_streaming");
        } else {
            l.run("go".to_string(), None).await.expect("run");
        }
        let second = model.prompts().pop().unwrap_or_default();
        serde_json::from_str(&second).expect("request is a JSON message array")
    }
    for streaming in [false, true] {
        let without = requests(false, streaming).await;
        let with = requests(true, streaming).await;
        assert_eq!(without.len(), 3, "go / tool_use / denied tool_result only");
        assert_eq!(without[2]["role"], "tool");
        assert_eq!(without[2]["is_error"], true, "denial unchanged");
        assert!(!format!("{without:?}").contains("ok-gated"), "gated tool must not run");
        assert_eq!(with.len(), 4, "message appended once, after the denied tool_result");
        assert_eq!(with[..3], without[..], "permission outcome identical, streaming={streaming}");
        assert_eq!(with[3]["role"], "user");
        assert_eq!(with[3]["content"], format!("{MID_TURN_NOTE}\ny"));
    }
}
