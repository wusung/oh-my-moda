//! SA-355 c-2a：「不再詢問」第 2 項的效果檢查（fail-closed、plan 模式、ask 規則、參數一致）。

use super::*;
use crate::approval_prompt::dialog::SaveRule;
use crate::loop_::pre_tool_hook;
use super::super::tool_permission::GateCtx;
use oh_my_moda_config::settings::Settings;
use oh_my_moda_model::traits::{Generation, GenerationChunk, Model};
use serde_json::json;
use std::collections::HashMap;
use std::pin::Pin;
use std::sync::Arc;

struct NoModel;

#[async_trait::async_trait]
impl Model for NoModel {
    async fn generate(&self, _: &str, _: Option<Vec<Value>>) -> anyhow::Result<Generation> {
        anyhow::bail!("model is not used by the permission gate")
    }
    async fn stream(&self, _: &str, _: Option<Vec<Value>>) -> anyhow::Result<Pin<Box<dyn futures::Stream<Item = anyhow::Result<GenerationChunk>> + Send>>> {
        anyhow::bail!("model is not used by the permission gate")
    }
}

fn loop_with(settings: Settings) -> AgenticLoop {
    let mut settings = settings;
    settings.permissions.prompts = PermissionPrompts::User;
    settings.model.endpoint = "http://127.0.0.1:9".to_string();
    AgenticLoop::new(Arc::new(NoModel), HashMap::new(), Arc::new(settings))
}

/// 閘門回傳詢問時取出第 2 項；非詢問時為 `None`（測試條件未觸發詢問，需由呼叫端判斷）。
async fn offers(loop_: &AgenticLoop, args: Value) -> (ToolPermission, Option<SaveRule>) {
    let gate = loop_.permission_gate("webfetch", &args).await;
    let saved = match &gate {
        ToolPermission::NeedsPrompt(_, offers) => offers.save_rule.clone(),
        _ => None,
    };
    (gate, saved)
}

fn url() -> Value {
    json!({"url": "https://x.com/docs"})
}

#[tokio::test]
async fn plain_prompt_offers_the_host_rule() {
    let loop_ = loop_with(Settings::default());
    let (gate, saved) = offers(&loop_, url()).await;
    assert!(matches!(gate, ToolPermission::NeedsPrompt(..)), "{gate:?}");
    assert_eq!(saved.map(|s| s.rule).as_deref(), Some("WebFetch(domain:x.com)"));
}

/// 直接呼叫 `offers_for`（不經閘門）：測試條件與閘門判定相同，斷言不依賴終端狀態。
fn offer_for_webfetch(loop_: &AgenticLoop) -> Option<String> {
    let hook = pre_tool_hook::HookGate::default();
    let ctx = GateCtx::new("webfetch", &url(), None, &hook);
    let settings = loop_.settings.clone();
    loop_.offers_for(&ctx, &settings, PermissionMode::Manual, PermissionPrompts::User).save_rule.map(|s| s.rule)
}

#[test]
fn fail_closed_offers_nothing_and_the_control_offers_the_rule() {
    let mut fail = Settings::default();
    fail.permissions_fail_closed = true;
    assert_eq!(offer_for_webfetch(&loop_with(fail)), None);
    assert_eq!(offer_for_webfetch(&loop_with(Settings::default())).as_deref(), Some("WebFetch(domain:x.com)"));
}

#[test]
fn ask_rule_offers_nothing_and_the_control_offers_the_rule() {
    let mut ask = Settings::default();
    ask.permissions.ask = vec!["WebFetch(domain:x.com)".to_string()];
    assert_eq!(offer_for_webfetch(&loop_with(ask)), None);
    assert_eq!(offer_for_webfetch(&loop_with(Settings::default())).as_deref(), Some("WebFetch(domain:x.com)"));
}

/// 計畫模式：規則的 allow 先於模式矩陣，加上規則後同一呼叫放行，所以第 2 項照常提供（效果檢查通過）。
#[tokio::test]
async fn plan_mode_prompt_offers_the_rule_that_allows_it() {
    let loop_ = loop_with(Settings::default());
    loop_.plan_mode.set(PermissionMode::Plan);
    let (gate, saved) = offers(&loop_, url()).await;
    assert!(matches!(gate, ToolPermission::NeedsPrompt(..)), "{gate:?}");
    assert_eq!(saved.map(|s| s.rule).as_deref(), Some("WebFetch(domain:x.com)"));
}

#[tokio::test]
async fn sandbox_lock_offers_no_webfetch_rule() {
    let mut settings = Settings::default();
    settings.sandbox_locked = true;
    let loop_ = loop_with(settings);
    let (gate, saved) = offers(&loop_, url()).await;
    assert!(matches!(gate, ToolPermission::NeedsPrompt(..)), "{gate:?}");
    assert!(saved.is_none(), "沙箱鎖定時不得提供 WebFetch 第 2 項：{saved:?}");
}

#[test]
fn offered_rule_must_match_the_shown_arguments() {
    let offered = Offers { save_rule: Some(SaveRule { label: "l".into(), rule: "WebFetch(domain:x.com)".into() }), ..Offers::default() };
    assert!(consistent_with(offered.clone(), "webfetch", &json!({"url": "https://x.com/a"})).save_rule.is_some());
    assert!(consistent_with(offered, "webfetch", &json!({"url": "https://evil.example/"})).save_rule.is_none());
}

/// 有檔案工具的 loop（`file_target` 需要工具存在）。
fn loop_with_file_tools(settings: Settings) -> AgenticLoop {
    let mut settings = settings;
    settings.permissions.prompts = PermissionPrompts::User;
    settings.model.endpoint = "http://127.0.0.1:9".to_string();
    let tools: HashMap<String, Arc<dyn crate::tool::Tool>> = HashMap::from([
        ("write".to_string(), Arc::new(crate::tool::write::WriteTool::new()) as Arc<dyn crate::tool::Tool>),
        ("read".to_string(), Arc::new(crate::tool::read::ReadTool::new()) as Arc<dyn crate::tool::Tool>),
    ]);
    AgenticLoop::new(Arc::new(NoModel), tools, Arc::new(settings))
}

/// (accept edits 是否提供, 讀取目錄) — 直接呼叫 `offers_for`。
fn file_offers(loop_: &AgenticLoop, name: &str, args: Value, mode: PermissionMode) -> (bool, Option<std::path::PathBuf>) {
    let hook = pre_tool_hook::HookGate::default();
    let target = loop_.file_target(name, &args);
    let ctx = GateCtx::new(name, &args, target.as_ref(), &hook);
    let settings = loop_.settings.clone();
    let offers = loop_.offers_for(&ctx, &settings, mode, PermissionPrompts::User);
    (offers.accept_edits, offers.read_dir)
}

#[test]
fn accept_edits_is_offered_for_a_write_in_manual_mode_only() {
    let args = json!({"path": "offers_probe.txt", "content": "x"});
    let loop_ = loop_with_file_tools(Settings::default());
    assert!(file_offers(&loop_, "write", args.clone(), PermissionMode::Manual).0, "對照組：一般寫入提供第 2 項");
    assert!(!file_offers(&loop_, "write", args.clone(), PermissionMode::Plan).0, "非 Manual 模式不提供");
    let mut fail = Settings::default();
    fail.permissions_fail_closed = true;
    assert!(!file_offers(&loop_with_file_tools(fail), "write", args, PermissionMode::Manual).0, "fail-closed 時不提供");
}

#[test]
fn read_dir_is_offered_outside_the_working_directory() {
    let args = json!({"path": "/etc/hosts"});
    let loop_ = loop_with_file_tools(Settings::default());
    assert_eq!(file_offers(&loop_, "read", args, PermissionMode::Manual).1, Some(std::path::PathBuf::from("/etc")));
}

#[test]
fn applying_the_offers_switches_mode_and_adds_a_session_read_rule() {
    let loop_ = loop_with_file_tools(Settings::default());
    let denied = || PromptAnswer::Deny("no".into());
    assert!(matches!(loop_.apply_answer(Answer::AcceptEdits, &denied), PromptAnswer::Allow(None)));
    assert_eq!(loop_.plan_mode.get(), PermissionMode::AcceptEdits);
    assert!(matches!(loop_.apply_answer(Answer::ReadDir(std::path::PathBuf::from("/etc")), &denied), PromptAnswer::Allow(None)));
    let applied = loop_.session_rules.applied_to(&Settings::default()).expect("會話規則");
    assert!(applied.permissions.allow.iter().any(|r| r == "Read(//etc/**)"), "{:?}", applied.permissions.allow);
}
