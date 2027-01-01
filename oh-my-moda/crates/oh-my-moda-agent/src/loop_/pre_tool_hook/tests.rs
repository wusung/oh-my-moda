//! 串流路徑只執行一次 hook，以及 hook 的 `ask` 先於本會話檔案的免詢問。

use super::*;
use crate::loop_::tests::{counting_tool_setup, repeated_tool_call_model, tool_call_model};
use crate::tool::output_limit::{scope, store::ToolResults, OutputContext};
use crate::tool::{ReadTool, Tool, WriteTool};
use oh_my_moda_config::settings::{HookCommand, HookMatcher, PermissionMode};
use serde_json::json;
use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::Ordering;
use std::sync::Arc;

/// bypassPermissions，加上在 `count` 記錄次數並輸出 `output` 的 hook。
fn settings(count: &Path, output: &Value) -> Settings {
    let mut settings = Settings::default();
    settings.permissions.mode = PermissionMode::BypassPermissions;
    settings.permissions.headless = true;
    let command = format!("echo run >> '{}'; echo '{output}'", count.display());
    let hooks = vec![HookCommand { command, ..Default::default() }];
    settings.hooks.hooks.insert("PreToolUse".to_string(), vec![HookMatcher { hooks, ..Default::default() }]);
    settings
}

fn output(decision: &str, updated: Option<Value>) -> Value {
    let mut output = json!({"hookSpecificOutput": {"hookEventName": "PreToolUse", "permissionDecision": decision,
        "permissionDecisionReason": "WHY"}});
    if let Some(updated) = updated {
        output["hookSpecificOutput"]["updatedInput"] = updated;
    }
    output
}

#[tokio::test]
async fn streaming_runs_the_hook_once_per_call() {
    for (mode, decision, calls) in [
        (PermissionMode::BypassPermissions, "allow", 1),
        (PermissionMode::BypassPermissions, "ask", 0),
        (PermissionMode::BypassPermissions, "deny", 0),
        (PermissionMode::Plan, "allow", 1), // D-314：非唯讀 Bash 依一般權限規則，hook 的 allow 等同 allow 規則
    ] {
        let dir = tempfile::tempdir().unwrap();
        let count = dir.path().join("count");
        let mut settings = settings(&count, &output(decision, Some(json!({"command": "true"}))));
        settings.permissions.mode = mode;
        let (tools, counter) = counting_tool_setup();
        let model = tool_call_model("bash", json!({"command": "false"}));
        let mut loop_ = AgenticLoop::new(Arc::new(model), tools, Arc::new(settings));
        loop_.run_streaming("go".to_string(), None, |_| Box::pin(async {})).await.unwrap();
        assert_eq!(std::fs::read_to_string(&count).unwrap().lines().count(), 1, "{mode:?} {decision}");
        assert_eq!(counter.load(Ordering::SeqCst), calls, "{mode:?} {decision}");
    }
}

/// D-314：plan 模式下 hook 的 `allow` 不能讓 Write 執行；對照組 Manual 不受 plan 限制。
#[tokio::test]
async fn hook_allow_does_not_write_in_plan_mode() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().canonicalize().unwrap().join("f.txt");
    for (mode, refused) in [(PermissionMode::Plan, true), (PermissionMode::Manual, false)] {
        let mut settings = settings(&dir.path().join("count"), &output("allow", None));
        settings.permissions.mode = mode;
        let tools: HashMap<String, Arc<dyn Tool>> = HashMap::from([("write".to_string(), Arc::new(WriteTool) as _)]);
        let loop_ = AgenticLoop::new(Arc::new(tool_call_model("write", json!({}))), tools, Arc::new(settings));
        let args = json!({"path": file, "content": "y"});
        let prepared = loop_.prepare_call(&ToolCall { id: "t".into(), name: "write".into(), args }).await;
        let got = loop_.prepared_gate(&prepared).await;
        assert_eq!(matches!(&got, ToolPermission::Deny(why) if why.contains("while in plan mode")), refused, "{mode:?}：{got:?}");
    }
}

/// scratchpad 內的寫入、讀取平常免詢問；hook 的 `ask` 仍要詢問，沒有人能回答時拒絕。
#[tokio::test]
async fn ask_comes_before_the_scratchpad_exemption() {
    let dir = tempfile::tempdir().unwrap();
    let pad = dir.path().canonicalize().unwrap().join("pad");
    std::fs::create_dir(&pad).unwrap();
    let file = pad.join("f.txt");
    std::fs::write(&file, "x").unwrap();
    for (name, args) in [("write", json!({"path": file, "content": "y"})), ("read", json!({"path": file}))] {
        for (decision, denied) in [("ask", true), ("allow", false)] {
            let mut settings = settings(&dir.path().join("count"), &output(decision, None));
            settings.permissions.mode = PermissionMode::Manual;
            let tools: HashMap<String, Arc<dyn Tool>> =
                HashMap::from([("write".to_string(), Arc::new(WriteTool) as _), ("read".to_string(), Arc::new(ReadTool) as _)]);
            let mut loop_ = AgenticLoop::new(Arc::new(tool_call_model(name, json!({}))), tools, Arc::new(settings));
            loop_.set_scratchpad_dir(pad.clone());
            let without_hook = loop_.permission_gate(name, &args).await;
            assert!(matches!(without_hook, ToolPermission::Allow), "{name}：scratchpad 平常免詢問");
            let prepared = loop_.prepare_call(&ToolCall { id: "t".into(), name: name.into(), args: args.clone() }).await;
            let got = loop_.prepared_gate(&prepared).await;
            assert_eq!(matches!(&got, ToolPermission::Deny(why) if why == "WHY"), denied, "{name} {decision}：{got:?}");
        }
    }
}

/// 本會話存檔的工具輸出平常免詢問；hook 的 `ask` 仍要詢問。
#[tokio::test]
async fn ask_comes_before_the_saved_output_exemption() {
    let dir = tempfile::tempdir().unwrap();
    let results = Arc::new(ToolResults::for_session(dir.path(), "d196"));
    let file = results.save("bash", |f| std::io::Write::write_all(f, b"x")).unwrap();
    let mut settings = settings(&dir.path().join("count"), &output("ask", None));
    settings.permissions.mode = PermissionMode::Manual;
    let settings = Arc::new(settings);
    let tools: HashMap<String, Arc<dyn Tool>> = HashMap::from([("read".to_string(), Arc::new(ReadTool) as _)]);
    let loop_ = AgenticLoop::new(Arc::new(tool_call_model("read", json!({}))), tools, settings.clone());
    let args = json!({"path": file});
    scope(OutputContext { settings, results }, async {
        assert!(matches!(loop_.permission_gate("read", &args).await, ToolPermission::Allow), "平常免詢問");
        let prepared = loop_.prepare_call(&ToolCall { id: "t".into(), name: "read".into(), args: args.clone() }).await;
        let got = loop_.prepared_gate(&prepared).await;
        assert!(matches!(&got, ToolPermission::Deny(why) if why == "WHY"), "{got:?}");
    })
    .await;
}

/// 參數不是有效 JSON：hook 與工具都不執行，回合繼續（FR-323-20）。對照：有效的參數兩者各執行一次。
#[tokio::test]
async fn invalid_json_arguments_run_neither_the_hook_nor_the_tool() {
    for streaming in [false, true] {
        for (args, runs) in [(json!({"_raw_arguments": "{bad"}), 0), (json!({"command": "echo hi"}), 1)] {
            let dir = tempfile::tempdir().unwrap();
            let count = dir.path().join("count");
            let (tools, calls) = counting_tool_setup();
            let model = Arc::new(tool_call_model("bash", args));
            let mut agent = AgenticLoop::new(model, tools, Arc::new(settings(&count, &output("allow", None))));
            let answer = if streaming {
                agent.run_streaming("go".to_string(), None, |_| Box::pin(async {})).await
            } else {
                agent.run("go".to_string(), None).await
            };
            assert!(answer.unwrap().contains("done"), "{streaming}");
            assert_eq!(calls.load(Ordering::SeqCst), runs, "{streaming}");
            assert_eq!(std::fs::read_to_string(&count).unwrap_or_default().lines().count(), runs, "{streaming}");
        }
    }
}

/// 一直送同樣的無效參數時，由無進展偵測中止。
#[tokio::test]
async fn repeating_the_same_invalid_arguments_stops_the_run() {
    let dir = tempfile::tempdir().unwrap();
    let (tools, calls) = counting_tool_setup();
    let model = Arc::new(repeated_tool_call_model("bash", json!({"_raw_arguments": "{bad"}), 50));
    let mut agent = AgenticLoop::new(model, tools, Arc::new(settings(&dir.path().join("count"), &output("allow", None))));
    let error = agent.run("go".to_string(), None).await.unwrap_err().to_string();
    assert!(error.contains("no progress"), "{error}");
    assert_eq!(calls.load(Ordering::SeqCst), 0);
}

/// D-406：`(headless, tty)` 只有「非 headless 且有終端機」可以忽略 `defer`。
#[test]
fn defer_is_ignored_only_with_a_person_at_the_terminal() {
    for (headless, tty, ignored) in [(false, true, true), (false, false, false), (true, true, false), (true, false, false)] {
        assert_eq!(super::can_ignore_defer(headless, tty), ignored, "headless={headless} tty={tty}");
    }
}
