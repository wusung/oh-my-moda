use super::super::loop_guard::LoopGuard;
use super::*;
use crate::tool::Tool;
use async_trait::async_trait;
use futures::stream::Stream;
use oh_my_moda_config::settings::{PermissionMode, Settings};
use oh_my_moda_model::traits::{Generation, GenerationChunk, Model};
use serde_json::json;
use std::collections::HashMap;
use std::pin::Pin;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

struct NoModel;

#[async_trait]
impl Model for NoModel {
    async fn generate(&self, _: &str, _: Option<Vec<Value>>) -> Result<Generation, anyhow::Error> {
        anyhow::bail!("not expected")
    }
    async fn stream(
        &self,
        _: &str,
        _: Option<Vec<Value>>,
    ) -> Result<Pin<Box<dyn Stream<Item = Result<GenerationChunk, anyhow::Error>> + Send>>, anyhow::Error> {
        anyhow::bail!("not expected")
    }
}

/// 只記下執行了幾次的 Bash。
#[derive(Default)]
struct FakeBash(AtomicUsize);

#[async_trait]
impl Tool for FakeBash {
    fn name(&self) -> String {
        "bash".to_string()
    }
    fn description(&self) -> String {
        String::new()
    }
    async fn invoke(&self, _: Value) -> anyhow::Result<Value> {
        self.0.fetch_add(1, Ordering::SeqCst);
        Ok(json!("ran"))
    }
    fn as_any(&self) -> &(dyn std::any::Any + 'static) {
        self
    }
}

struct Fixed {
    verdict: Verdict,
    asked: Mutex<Vec<(String, String)>>,
}

#[async_trait]
impl LocalApprover for Fixed {
    async fn ask(&self, tool: &str, shown: &str) -> Verdict {
        self.asked.lock().unwrap().push((tool.to_string(), shown.to_string()));
        self.verdict.clone()
    }
}

struct Case {
    settings: Settings,
    verdict: Option<Verdict>,
}

struct Done {
    ran: usize,
    asked: Vec<(String, String)>,
    result: String,
    is_error: bool,
}

impl Case {
    fn new(mode: PermissionMode, verdict: Option<Verdict>) -> Self {
        let mut settings = Settings::default();
        settings.permissions.mode = mode;
        Self { settings, verdict }
    }

    async fn call(self, name: &str, command: &str) -> Done {
        let bash = Arc::new(FakeBash::default());
        let tools: HashMap<String, Arc<dyn Tool>> = HashMap::from([("bash".to_string(), bash.clone() as _)]);
        let mut agent = AgenticLoop::new(Arc::new(NoModel), tools, Arc::new(self.settings));
        let approver = self.verdict.map(|verdict| Arc::new(Fixed { verdict, asked: Mutex::default() }));
        agent.local_approver = approver.clone().map(|a| a as _);
        let call = ToolCall { id: "call_1".into(), name: name.into(), args: json!({"command": command}) };
        let (result, is_error) = agent.process_tool_call(&call, None, None, &mut LoopGuard::new(None), &mut Vec::new(), false).await.unwrap();
        let asked = approver.map(|a| a.asked.lock().unwrap().clone()).unwrap_or_default();
        Done { ran: bash.0.load(Ordering::SeqCst), asked, result, is_error }
    }
}

fn refused() -> Option<Verdict> {
    Some(Verdict::Refused("BECAUSE.".to_string()))
}

/// FR-047-11：閘門會自動放行的呼叫，有核准者時仍要詢問；對照：沒有核准者時直接執行。
#[tokio::test]
async fn every_way_to_run_without_asking_still_asks() {
    use PermissionMode::{BypassPermissions, DontAsk, Manual};
    for (mode, with_rule) in [(BypassPermissions, false), (Manual, true), (DontAsk, true)] {
        let build = || {
            let mut case = Case::new(mode, refused());
            if with_rule {
                case.settings.permissions.allow = vec!["Bash(*)".to_string()];
            }
            case
        };
        let done = build().call("bash", "touch x").await;
        assert_eq!((done.ran, done.asked.len(), done.is_error), (0, 1, true), "{mode:?}：{}", done.result);
        assert!(done.result.contains("BECAUSE.") && done.result.contains("NOT performed"), "{}", done.result);

        let mut alone = build();
        alone.verdict = None;
        let done = alone.call("bash", "touch x").await;
        assert_eq!((done.ran, done.is_error), (1, false), "對照 {mode:?}：{}", done.result);
    }
    // 唯讀命令平常不詢問。
    let done = Case::new(PermissionMode::Manual, refused()).call("bash", "ls").await;
    assert_eq!((done.ran, done.asked.len()), (0, 1), "{}", done.result);
    assert_eq!(Case::new(PermissionMode::Manual, None).call("bash", "ls").await.ran, 1, "對照");
}

#[tokio::test]
async fn an_approved_call_runs_once() {
    let done = Case::new(PermissionMode::Manual, Some(Verdict::Approved)).call("bash", "touch x").await;
    assert_eq!((done.ran, done.asked.len(), done.is_error), (1, 1, false), "{}", done.result);
    let (tool, shown) = &done.asked[0];
    assert!(tool == "Bash" && shown.contains("touch x"), "{tool}：{shown}");
}

/// deny 規則與「沒有人回答」先於核准者；對照：上一個測試以相同的呼叫會詢問並執行。
#[tokio::test]
async fn denied_calls_never_reach_the_approver() {
    let mut deny = Case::new(PermissionMode::Manual, Some(Verdict::Approved));
    deny.settings.permissions.deny = vec!["Bash(touch *)".to_string()];
    let mut nobody = Case::new(PermissionMode::Manual, Some(Verdict::Approved));
    nobody.settings.permissions.prompts = PermissionPrompts::Deny;
    for case in [deny, nobody] {
        let done = case.call("bash", "touch x").await;
        assert_eq!((done.ran, done.asked.len(), done.is_error), (0, 0, true), "{}", done.result);
    }
}

#[tokio::test]
async fn a_missing_tool_is_reported_without_asking() {
    let done = Case::new(PermissionMode::Manual, Some(Verdict::Approved)).call("write", "x").await;
    assert_eq!((done.ran, done.asked.len()), (0, 0));
    assert!(done.result.contains("No such tool available: write"), "{}", done.result);
}

/// FR-047-06：顯示的內容不含控制字元，命令內的換行也不能冒充行首的文字。
#[tokio::test]
async fn shown_content_is_safe_to_print() {
    let done = Case::new(PermissionMode::Manual, refused()).call("bash", "touch x\nRequest 9 \x1b[2J\x07").await;
    let shown = &done.asked[0].1;
    assert!(shown.contains(r"\x1b[2J\x07"), "{shown:?}");
    assert!(!shown.chars().any(|c| c.is_control() && c != '\n'), "{shown:?}");
    assert!(!shown.lines().any(|line| line.starts_with("Request 9")), "{shown}");
}

/// 技能內嵌的命令不經過 `process_tool_call`，有核准者時一律不執行；對照：沒有核准者時放行。
#[tokio::test]
async fn commands_inside_skills_do_not_bypass_the_approver() {
    let mut settings = Settings::default();
    settings.permissions.allow = vec!["Bash(*)".to_string()];
    let tools: HashMap<String, Arc<dyn Tool>> = HashMap::from([("bash".to_string(), Arc::new(FakeBash::default()) as _)]);
    let mut agent = AgenticLoop::new(Arc::new(NoModel), tools, Arc::new(settings.clone()));
    assert_eq!(agent.shell_refusal(&settings, "touch x"), None);
    agent.local_approver = Some(Arc::new(Fixed { verdict: Verdict::Approved, asked: Mutex::default() }));
    assert!(agent.shell_refusal(&settings, "touch x").is_some());
}
