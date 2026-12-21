//! D-067：正式路徑上 read／glob／grep 的 `requires_permission()` 為 false（D-095），
//! 工作目錄範圍檢查仍須生效；其他免權限工具維持 `ReadOnly`。

use oh_my_moda_config::permission::{classify_tool, decide, Decision, ToolClass};
use oh_my_moda_config::permission_rules::RuleDecision;
use oh_my_moda_config::settings::{PermissionMode, PermissionPrompts};
use serde_json::{json, Value};
use std::path::Path;

/// 以 read／glob／grep 的實際屬性（requires_permission=false）分類後決策。
fn gate(mode: PermissionMode, rule: &RuleDecision, tool: &str, args: &Value, cwd: &Path) -> Decision {
    let class = classify_tool(tool, args, cwd, None, false);
    decide(mode, PermissionPrompts::User, true, class, rule, false, None, tool)
}

/// 三個工具各一組指向 `dir` 內的呼叫。
fn calls(dir: &str) -> [(&'static str, Value); 3] {
    [
        ("read", json!({ "path": format!("{dir}/a.txt") })),
        ("glob", json!({ "pattern": format!("{dir}/**/*.txt") })),
        ("grep", json!({ "pattern": "x", "path": dir })),
    ]
}

fn dirs() -> (tempfile::TempDir, tempfile::TempDir) {
    let mk = |tag: &str| tempfile::Builder::new().prefix(tag).tempdir().expect("tempdir");
    (mk("ommd-d067-cwd-"), mk("ommd-d067-out-"))
}

#[test]
fn d067_exempt_read_tools_prompt_outside_working_dirs() {
    let (cwd, out) = dirs();
    let out = out.path().canonicalize().unwrap();
    let out = out.to_str().unwrap();
    for mode in [PermissionMode::Manual, PermissionMode::AcceptEdits, PermissionMode::Plan] {
        for (tool, args) in calls(out) {
            match gate(mode, &RuleDecision::Unmatched, tool, &args, cwd.path()) {
                Decision::Prompt { reason } => assert!(reason.contains(out), "{mode:?} {tool}: {reason}"),
                other => panic!("{mode:?} {tool}: expected Prompt, got {other:?}"),
            }
        }
    }
}

#[test]
fn d067_exempt_read_tools_allowed_inside_cwd() {
    let (cwd, _out) = dirs();
    let abs = cwd.path().to_str().unwrap().to_string();
    for mode in [PermissionMode::Manual, PermissionMode::AcceptEdits, PermissionMode::Plan] {
        for (tool, args) in calls(&abs).into_iter().chain(calls(".")) {
            let got = gate(mode, &RuleDecision::Unmatched, tool, &args, cwd.path());
            assert_eq!(got, Decision::Allow, "{mode:?} {tool} {args}");
        }
    }
}

#[test]
fn d067_parent_traversal_is_outside() {
    let (cwd, _out) = dirs();
    for (tool, args) in calls("..") {
        let got = gate(PermissionMode::Manual, &RuleDecision::Unmatched, tool, &args, cwd.path());
        assert!(matches!(got, Decision::Prompt { .. }), "{tool}: {got:?}");
    }
}

#[test]
fn d067_auto_bypass_and_rules_unchanged() {
    let (cwd, out) = dirs();
    let deny = RuleDecision::Deny("Read".to_string());
    let allow = RuleDecision::Allow("Read".to_string());
    for (tool, args) in calls(out.path().to_str().unwrap()) {
        for mode in [PermissionMode::Auto, PermissionMode::BypassPermissions] {
            assert_eq!(gate(mode, &RuleDecision::Unmatched, tool, &args, cwd.path()), Decision::Allow);
        }
        assert_eq!(gate(PermissionMode::Manual, &allow, tool, &args, cwd.path()), Decision::Allow);
        assert!(matches!(gate(PermissionMode::Manual, &deny, tool, &args, cwd.path()), Decision::Deny { .. }));
    }
}

#[test]
fn d067_other_exempt_tools_stay_readonly() {
    let (cwd, _out) = dirs();
    for tool in ["todowrite", "agent", "sendmessage"] {
        let class = classify_tool(tool, &json!({ "path": "/etc/hosts" }), cwd.path(), None, false);
        assert_eq!(class, ToolClass::ReadOnly, "{tool}");
    }
}
