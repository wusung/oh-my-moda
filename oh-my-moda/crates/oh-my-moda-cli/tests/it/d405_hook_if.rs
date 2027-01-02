//! D-405：ommd 尚未支援 hook 的 `if`，帶 `if` 的 hook 不能核准。`-p`、模型是本機 stub，以 `touch ran` 是否執行判定。
//!
//! 每個「不能核准」都有只拿掉 `if`、會執行的對照。
#![cfg(unix)]

use crate::d217_support::stub::{Reply, Stub};
use crate::d217_support::Sandbox;
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::process::Stdio;

const CONDITION: &str = "Bash(npm test D405-SECRET)";
const PRE: &str = "PreToolUse";
const REQUEST: &str = "PermissionRequest";

fn pre(decision: &str) -> Value {
    json!({"hookSpecificOutput": {"hookEventName": PRE, "permissionDecision": decision, "permissionDecisionReason": "WHY"}})
}

fn request_allow(updated: Option<&str>) -> Value {
    let mut decision = json!({"behavior": "allow"});
    if let Some(command) = updated {
        decision["updatedInput"] = json!({"command": command});
    }
    json!({"hookSpecificOutput": {"hookEventName": REQUEST, "decision": decision}})
}

/// 印出 `output` 的 command hook；`condition` 是 `if` 的值。
fn hook(sb: &Sandbox, name: &str, output: &Value, condition: Option<Value>) -> Value {
    let file = sb.path(name);
    std::fs::write(&file, output.to_string()).unwrap();
    let mut hook = json!({"type": "command", "command": format!("cat >/dev/null; cat '{}'", file.display())});
    if let Some(condition) = condition {
        hook["if"] = condition;
    }
    hook
}

fn hooks(event: &str, list: Vec<Value>) -> Value {
    json!({event: [{"matcher": "Bash", "hooks": list}]})
}

/// `ommd <args> -p go`，模型呼叫一次 Bash；回傳 stderr。
fn print(sb: &Sandbox, args: &[&str], command: &str) -> String {
    let call = json!({"type": "tool_use", "id": "c", "name": "bash", "input": {"command": command}});
    let (stub, port) = Stub::start(vec![Reply::Json(vec![call])]);
    let args: Vec<&str> = args.iter().copied().chain(["-p", "go"]).collect();
    let out = sb.command(port, &args).stdin(Stdio::null()).output().unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(stub.received() >= 2, "工具呼叫沒有回到模型：{stderr}");
    stderr
}

/// 設定檔中只有一個 hook 時 `touch ran` 是否執行。
fn runs(event: &str, output: Value, condition: Option<Value>, mode: &str) -> bool {
    let sb = Sandbox::new();
    let hook = hook(&sb, "hook.json", &output, condition);
    sb.settings(json!({"hooks": hooks(event, vec![hook])}));
    print(&sb, &["--permission-mode", mode], "touch ran");
    sb.ran("ran")
}

fn when() -> Option<Value> {
    Some(json!(CONDITION))
}

#[test]
fn a_conditional_hook_cannot_approve() {
    for (event, output) in [(PRE, pre("allow")), (PRE, json!({"decision": "approve"})), (REQUEST, request_allow(None))] {
        assert!(!runs(event, output.clone(), when(), "default"), "{output}");
        assert!(runs(event, output.clone(), None, "default"), "對照 {output}");
    }
}

#[test]
fn a_condition_of_the_wrong_type_still_withholds_approval() {
    for condition in [json!(5), json!({"a": 1}), json!("")] {
        assert!(!runs(PRE, pre("allow"), Some(condition.clone()), "default"), "{condition}");
        assert!(!runs(PRE, pre("deny"), Some(condition.clone()), "bypassPermissions"), "deny 仍生效 {condition}");
    }
}

#[test]
fn a_conditional_hook_still_refuses_and_asks() {
    for decision in ["deny", "ask"] {
        assert!(!runs(PRE, pre(decision), when(), "bypassPermissions"), "{decision}");
    }
    assert!(runs(PRE, pre("allow"), when(), "bypassPermissions"), "對照");
    let sb = Sandbox::new();
    let blocking = json!({"type": "command", "command": "cat >/dev/null; exit 2", "if": CONDITION});
    sb.settings(json!({"hooks": hooks(PRE, vec![blocking])}));
    print(&sb, &["--permission-mode", "bypassPermissions"], "touch ran");
    assert!(!sb.ran("ran"), "exit 2");
}

#[test]
fn a_rewritten_command_is_judged_by_the_normal_rules() {
    let mut output = pre("allow");
    output["hookSpecificOutput"]["updatedInput"] = json!({"command": "touch ran"});
    for (allow, condition, expected) in [
        (vec!["Bash(touch before)"], when(), false),
        (vec!["Bash(touch before)", "Bash(touch ran)"], when(), true),
        (vec!["Bash(touch before)"], None, true),
    ] {
        let sb = Sandbox::new();
        let hook = hook(&sb, "hook.json", &output, condition.clone());
        sb.settings(json!({"permissions": {"allow": allow}, "hooks": hooks(PRE, vec![hook])}));
        print(&sb, &[], "touch before");
        assert_eq!(sb.ran("ran"), expected, "{allow:?} {condition:?}");
        assert!(!sb.ran("before"), "改寫不得退回原命令：{allow:?} {condition:?}");
    }
}

#[test]
fn a_conditional_permission_request_rewrite_is_not_adopted() {
    for (condition, expected) in [(when(), false), (None, true)] {
        let sb = Sandbox::new();
        let hook = hook(&sb, "hook.json", &request_allow(Some("touch ran")), condition);
        sb.settings(json!({"hooks": hooks(REQUEST, vec![hook])}));
        print(&sb, &[], "touch before");
        assert_eq!((sb.ran("ran"), sb.ran("before")), (expected, false));
    }
}

#[test]
fn hooks_that_differ_only_by_the_condition_both_run() {
    let sb = Sandbox::new();
    let plain = json!({"type": "command", "command": "cat >/dev/null; echo x >> count"});
    let mut conditional = plain.clone();
    conditional["if"] = json!(CONDITION);
    sb.settings(json!({"hooks": hooks(PRE, vec![plain, conditional])}));
    print(&sb, &[], "true");
    assert_eq!(std::fs::read_to_string(sb.path("proj/count")).unwrap().lines().count(), 2);
}

#[test]
fn the_settings_warning_names_the_event_and_file_only_once() {
    for (condition, expected) in [(when(), 1), (None, 0)] {
        let sb = Sandbox::new();
        let first = hook(&sb, "a.json", &pre("allow"), condition.clone());
        let second = hook(&sb, "b.json", &pre("allow"), condition);
        sb.settings(json!({"hooks": hooks(PRE, vec![first, second])}));
        let stderr = print(&sb, &[], "true");
        let lines: Vec<_> = stderr.lines().filter(|l| l.contains("if 欄位")).collect();
        assert_eq!(lines.len(), expected, "{stderr}");
        assert!(lines.iter().all(|l| l.contains("hooks.PreToolUse") && l.contains("settings.json")), "{stderr}");
        assert!(!stderr.contains("D405-SECRET"), "{stderr}");
    }
}

/// 固定回應 `body` 的 HTTP hook 服務。
fn serve(body: String) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let _ = stream.read(&mut [0u8; 65536]);
            let head = "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\nconnection: close\r\ncontent-length";
            let _ = write!(stream, "{head}: {}\r\n\r\n{body}", body.len());
        }
    });
    port
}

#[test]
fn a_conditional_http_hook_cannot_approve() {
    for (condition, expected) in [(when(), false), (None, true)] {
        let sb = Sandbox::new();
        let mut hook = json!({"type": "http", "url": format!("http://127.0.0.1:{}/h", serve(pre("allow").to_string()))});
        if let Some(condition) = condition {
            hook["if"] = condition;
        }
        sb.settings(json!({"hooks": hooks(PRE, vec![hook])}));
        print(&sb, &[], "touch ran");
        assert_eq!(sb.ran("ran"), expected);
    }
}

#[test]
fn a_conditional_plugin_hook_cannot_approve() {
    for (condition, expected) in [(when(), false), (None, true)] {
        let sb = Sandbox::new();
        let hook = hook(&sb, "hook.json", &pre("allow"), condition);
        let plugin = sb.path("plugin");
        std::fs::create_dir_all(plugin.join(".claude-plugin")).unwrap();
        std::fs::create_dir_all(plugin.join("hooks")).unwrap();
        std::fs::write(plugin.join(".claude-plugin/plugin.json"), json!({"name": "d405"}).to_string()).unwrap();
        std::fs::write(plugin.join("hooks/hooks.json"), json!({"hooks": hooks(PRE, vec![hook])}).to_string()).unwrap();
        let stderr = print(&sb, &["--plugin-dir", plugin.to_str().unwrap()], "touch ran");
        assert_eq!(sb.ran("ran"), expected, "{stderr}");
        assert_eq!(stderr.contains("不能核准"), !expected, "{stderr}");
    }
}

#[test]
fn a_conditional_agent_hook_cannot_approve() {
    for (condition, expected) in [(when(), false), (None, true)] {
        let sb = Sandbox::new();
        let hook = hook(&sb, "hook.json", &pre("allow"), condition);
        std::fs::create_dir_all(sb.path("home/.claude/agents")).unwrap();
        let agent = format!("---\nname: d405\ndescription: d405\nhooks: {}\n---\nbody\n", hooks(PRE, vec![hook]));
        std::fs::write(sb.path("home/.claude/agents/d405.md"), agent).unwrap();
        let stderr = print(&sb, &["--agent", "d405"], "touch ran");
        assert_eq!(sb.ran("ran"), expected, "{stderr}");
    }
}
