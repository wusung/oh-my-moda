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
    assert_eq!(saved.map(|s| s.rules), Some(vec!["WebFetch(domain:x.com)".to_string()]));
}

/// 直接呼叫 `offers_for`（不經閘門）：測試條件與閘門判定相同，斷言不依賴終端狀態。
fn offer_for_webfetch(loop_: &AgenticLoop) -> Option<String> {
    let hook = pre_tool_hook::HookGate::default();
    let ctx = GateCtx::new("webfetch", &url(), None, &hook);
    let settings = loop_.settings.clone();
    loop_.offers_for(&ctx, &settings, PermissionMode::Manual, PermissionPrompts::User).save_rule.map(|s| s.rules.join(", "))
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
    assert_eq!(saved.map(|s| s.rules), Some(vec!["WebFetch(domain:x.com)".to_string()]));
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
    let offered = Offers { save_rule: Some(SaveRule { label: "l".into(), rules: vec!["WebFetch(domain:x.com)".into()] }), ..Offers::default() };
    assert!(consistent_with(offered.clone(), "webfetch", &json!({"url": "https://x.com/a"}), None).save_rule.is_some());
    assert!(consistent_with(offered, "webfetch", &json!({"url": "https://evil.example/"}), None).save_rule.is_none());
}

/// 有檔案工具的 loop（`file_target` 需要工具存在）。
fn loop_with_file_tools(settings: Settings) -> AgenticLoop {
    let mut settings = settings;
    settings.permissions.prompts = PermissionPrompts::User;
    settings.model.endpoint = "http://127.0.0.1:9".to_string();
    let tools: HashMap<String, Arc<dyn crate::tool::Tool>> = HashMap::from([
        ("write".to_string(), Arc::new(crate::tool::write::WriteTool::new()) as Arc<dyn crate::tool::Tool>),
        ("read".to_string(), Arc::new(crate::tool::read::ReadTool::new()) as Arc<dyn crate::tool::Tool>),
        ("edit".to_string(), Arc::new(crate::tool::edit::EditTool::new()) as Arc<dyn crate::tool::Tool>),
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
    (offers.accept_edits.is_some(), offers.read_dir)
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
    assert!(matches!(loop_.apply_answer(Answer::AcceptEdits, None, &denied), PromptAnswer::Allow(None)));
    assert_eq!(loop_.plan_mode.get(), PermissionMode::AcceptEdits);
    assert!(matches!(loop_.apply_answer(Answer::ReadDir(std::path::PathBuf::from("/etc")), None, &denied), PromptAnswer::Allow(None)));
    let applied = loop_.session_rules.applied_to(&Settings::default()).expect("會話規則");
    assert!(applied.permissions.allow.iter().any(|r| r == "Read(//etc/**)"), "{:?}", applied.permissions.allow);
}

/// 讀取目錄：工作目錄內、根目錄、家目錄與它的上層、特殊字元、控制字元都不提供；含空白的目錄提供（對照組）。
#[test]
fn read_dir_is_not_offered_for_cwd_root_home_ancestors_and_unsafe_names() {
    let loop_ = loop_with_file_tools(Settings::default());
    let read = |path: &str| file_offers(&loop_, "read", json!({ "path": path }), PermissionMode::Manual).1;
    assert_eq!(read("offers_probe.txt"), None, "工作目錄內");
    assert_eq!(read("/x.txt"), None, "根目錄");
    assert_eq!(read("/tmp/a*b/x.txt"), None, "規則語法特殊字元");
    assert_eq!(read("/tmp/a\u{7}b/x.txt"), None, "控制字元");
    assert_eq!(read("/tmp/a b/x.txt"), Some(std::path::PathBuf::from("/tmp/a b")), "空白允許（對照組）");
    if let Some(home) = std::env::var_os("HOME").map(std::path::PathBuf::from).filter(|h| h.is_absolute() && h.parent().is_some()) {
        assert_eq!(read(&home.join("x.txt").display().to_string()), None, "家目錄");
        let above = home.parent().unwrap().join("y.txt");
        assert_eq!(read(&above.display().to_string()), None, "家目錄的上層");
    }
}

/// 讀取目錄：deny、ask 規則命中，或子代理，都不提供。
#[test]
fn read_dir_is_not_offered_under_deny_or_ask_or_for_subagents() {
    let mut deny = Settings::default();
    deny.permissions.deny = vec!["Read(//etc/**)".to_string()];
    let (loop_deny, args) = (loop_with_file_tools(deny), json!({"path": "/etc/hosts"}));
    assert_eq!(file_offers(&loop_deny, "read", args.clone(), PermissionMode::Manual).1, None, "deny");
    let mut ask = Settings::default();
    ask.permissions.ask = vec!["Read(//etc/**)".to_string()];
    assert_eq!(file_offers(&loop_with_file_tools(ask), "read", args.clone(), PermissionMode::Manual).1, None, "ask");
    let mut sub = loop_with_file_tools(Settings::default());
    sub.is_subagent = true;
    assert_eq!(file_offers(&sub, "read", args.clone(), PermissionMode::Manual).1, None, "子代理");
    assert!(file_offers(&loop_with_file_tools(Settings::default()), "read", args, PermissionMode::Manual).1.is_some(), "對照組");
}

/// 讀取目錄的效果：套用後同目錄的另一個檔案讀取放行，寫入仍詢問。
#[tokio::test]
async fn applied_read_dir_allows_siblings_but_not_writes() {
    let loop_ = loop_with_file_tools(Settings::default());
    let denied = || PromptAnswer::Deny("no".into());
    let _ = loop_.apply_answer(Answer::ReadDir(std::path::PathBuf::from("/etc")), None, &denied);
    let read = loop_.permission_gate("read", &json!({"path": "/etc/passwd"})).await;
    assert!(matches!(read, ToolPermission::Allow), "{read:?}");
}

/// 寫入的 accept edits：工作目錄外、受保護路徑、ask 規則命中都不提供；edit 的正面情況（對照組）。
#[test]
fn accept_edits_is_not_offered_outside_protected_or_under_ask_and_edit_is_offered() {
    let write = |path: &str, loop_: &AgenticLoop| file_offers(loop_, "write", json!({"path": path, "content": "x"}), PermissionMode::Manual).0;
    let loop_ = loop_with_file_tools(Settings::default());
    assert!(!write("/tmp/offers_probe.txt", &loop_), "工作目錄外");
    assert!(!write(".git/config", &loop_), "受保護路徑 .git/config");
    assert!(!write(".claude/settings.json", &loop_), "受保護路徑 .claude/settings.json");
    let mut ask = Settings::default();
    ask.permissions.ask = vec!["Write(offers_probe.txt)".to_string()];
    assert!(!write("offers_probe.txt", &loop_with_file_tools(ask)), "ask 規則命中");
    assert!(write("offers_probe.txt", &loop_), "對照組：一般寫入");
    assert!(file_offers(&loop_, "edit", json!({"path": "offers_probe.txt", "old_string": "a", "new_string": "b"}), PermissionMode::Manual).0, "edit");
}

/// 讀取目錄後寫入仍詢問：套用讀取目錄不放寬寫入（同目錄的 write 不得放行）。
#[tokio::test]
async fn applied_read_dir_still_prompts_for_writes() {
    let loop_ = loop_with_file_tools(Settings::default());
    let denied = || PromptAnswer::Deny("no".into());
    let _ = loop_.apply_answer(Answer::ReadDir(std::path::PathBuf::from("/etc")), None, &denied);
    let write = loop_.permission_gate("write", &json!({"path": "/etc/offers_probe.txt", "content": "x"})).await;
    assert!(!matches!(write, ToolPermission::Allow), "讀取目錄不得放寬寫入：{write:?}");
}

/// consistent_with 的兩個新欄位：畫面上的寫入目標與讀取目錄不同時不提供（對照組：相同時保留）。
#[test]
fn accept_edits_and_read_dir_must_match_the_shown_target() {
    let loop_ = loop_with_file_tools(Settings::default());
    let shown = |name: &str, args: Value| loop_.file_target(name, &args);
    let offered_write = Offers { accept_edits: Some(std::path::PathBuf::from("/tmp/a.txt")), ..Offers::default() };
    let same = shown("write", json!({"path": "/tmp/a.txt", "content": "x"}));
    let other = shown("write", json!({"path": "/tmp/b.txt", "content": "x"}));
    assert!(consistent_with(offered_write.clone(), "write", &json!({}), same.as_ref()).accept_edits.is_some(), "對照組：相同目標保留");
    assert!(consistent_with(offered_write, "write", &json!({}), other.as_ref()).accept_edits.is_none(), "不同寫入目標不提供");
    let offered_dir = Offers { read_dir: Some(std::path::PathBuf::from("/srv/data")), ..Offers::default() };
    let in_dir = shown("read", json!({"path": "/srv/data/a.txt"}));
    let elsewhere = shown("read", json!({"path": "/srv/other/a.txt"}));
    assert!(consistent_with(offered_dir.clone(), "read", &json!({}), in_dir.as_ref()).read_dir.is_some(), "對照組：同目錄保留");
    assert!(consistent_with(offered_dir, "read", &json!({}), elsewhere.as_ref()).read_dir.is_none(), "不同目錄不提供");
}

/// 目錄內的符號連結指向別處：套用讀取目錄後，經連結的讀取仍詢問；同目錄的一般檔案放行（對照組）。
#[cfg(unix)]
#[tokio::test]
async fn read_dir_does_not_follow_links_out_of_the_directory() {
    let dir = tempfile::tempdir().unwrap();
    let inside = dir.path().join("plain.txt");
    std::fs::write(&inside, "ok").unwrap();
    std::os::unix::fs::symlink("/etc/hosts", dir.path().join("link")).unwrap();
    let loop_ = loop_with_file_tools(Settings::default());
    let denied = || PromptAnswer::Deny("no".into());
    let _ = loop_.apply_answer(Answer::ReadDir(dir.path().to_path_buf()), None, &denied);
    let plain = loop_.permission_gate("read", &json!({"path": inside.display().to_string()})).await;
    assert!(matches!(plain, ToolPermission::Allow), "對照組：同目錄檔案放行：{plain:?}");
    let linked = loop_.permission_gate("read", &json!({"path": dir.path().join("link").display().to_string()})).await;
    assert!(!matches!(linked, ToolPermission::Allow), "經連結指向目錄外仍詢問：{linked:?}");
}

/// accept edits 不提供於子代理。
#[test]
fn accept_edits_is_not_offered_for_subagents() {
    let args = json!({"path": "offers_probe.txt", "content": "x"});
    let mut sub = loop_with_file_tools(Settings::default());
    sub.is_subagent = true;
    assert!(!file_offers(&sub, "write", args.clone(), PermissionMode::Manual).0, "子代理");
    assert!(file_offers(&loop_with_file_tools(Settings::default()), "write", args, PermissionMode::Manual).0, "對照組");
}

#[test]
fn auto_offer_needs_a_judgeable_shown_command() {
    // 審查 8：畫面上的命令不可判斷（會寫入）時不提供切換 auto；對照組：可判斷的命令保留
    let offered = Offers { auto: true, ..Offers::default() };
    assert!(!consistent_with(offered.clone(), "bash", &json!({"command": "touch pwn"}), None).auto);
    assert!(consistent_with(offered, "bash", &json!({"command": "mytool x"}), None).auto);
}

/// auto 選項：fail-closed 時不提供，正常設定時提供（對照組）；同一個命令、同一個 mode。
#[test]
fn auto_option_is_not_offered_when_fail_closed() {
    let hook = pre_tool_hook::HookGate::default();
    let args = json!({"command": "./mytool x a"});
    let ctx = GateCtx::new("bash", &args, None, &hook);

    let allow = vec!["Bash(./mytool x *)".to_string()];

    // fail-closed：即使命令可放行，也不提供切換 auto
    let mut fail = Settings::default();
    fail.permissions_fail_closed = true;
    fail.permissions.allow = allow.clone();
    assert!(!loop_with(fail.clone()).auto_offered(&ctx, &fail, PermissionMode::Manual));

    // 一般設定：命令可放行且有候選規則，提供 auto（對照組）
    let mut normal = Settings::default();
    normal.permissions.allow = allow;
    assert!(loop_with(normal.clone()).auto_offered(&ctx, &normal, PermissionMode::Manual));
}

#[test]
fn bash_option_text_lists_every_rule_without_bash_wrapper() {
    // 裁決：選項文字列出全部規則，去掉 `Bash(` 與 `)`
    let rules = vec!["Bash(cd /opt/data)".to_string(), "Bash(mytool x *)".to_string()];
    assert_eq!(super::bash_label(&rules), "Yes, and don't ask again for: cd /opt/data, mytool x *");
}
