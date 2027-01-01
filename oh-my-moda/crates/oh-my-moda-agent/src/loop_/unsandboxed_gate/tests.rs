//! 權限閘門以非互動執行，所以「詢問」的結果是拒絕；是否放行、送分類器與原因文字可分辨各情況。

use super::super::tool_permission::tests::gate_with;
use super::*;
use oh_my_moda_config::settings::{PermissionMode, Settings};
use serde_json::json;

const PARAM: &str = "Bash(dangerouslyDisableSandbox:true)";
const LABEL: &str = "Run outside of the sandbox: ";

struct Rules<'a> {
    allow: &'a [&'a str],
    ask: &'a [&'a str],
    deny: &'a [&'a str],
}

const NONE: Rules = Rules { allow: &[], ask: &[], deny: &[] };

async fn gate(mode: PermissionMode, rules: &Rules<'_>, command: &str, unsandboxed: bool) -> ToolPermission {
    let list = |rules: &[&str]| rules.iter().map(|r| r.to_string()).collect::<Vec<_>>();
    let mut settings = Settings::default();
    settings.permissions.mode = mode;
    settings.permissions.allow = list(rules.allow);
    settings.permissions.ask = list(rules.ask);
    settings.permissions.deny = list(rules.deny);
    let mut args = json!({ "command": command });
    if unsandboxed {
        args["dangerouslyDisableSandbox"] = json!(true);
    }
    gate_with(settings, args).await
}

fn allowed(gate: &ToolPermission) -> bool {
    matches!(gate, ToolPermission::Allow)
}

/// 沒有直接放行，而且原因說明是沙箱外執行。
fn held(gate: &ToolPermission) -> bool {
    matches!(gate, ToolPermission::Deny(reason) | ToolPermission::NeedsPrompt(reason, _) if reason.starts_with(LABEL))
}

/// 唯讀命令與 acceptEdits 的檔案指令平常免詢問，要求沙箱外執行時不免。
#[tokio::test]
async fn commands_that_run_freely_need_approval_outside() {
    for (mode, command) in [
        (PermissionMode::Manual, "ls"),
        (PermissionMode::AcceptEdits, "ls"),
        (PermissionMode::AcceptEdits, "touch sa354-new"),
        (PermissionMode::DontAsk, "ls"),
    ] {
        let outside = gate(mode, &NONE, command, true).await;
        assert!(held(&outside), "{mode:?} {command}：{outside:?}");
        let inside = gate(mode, &NONE, command, false).await;
        assert!(allowed(&inside), "對照 {mode:?} {command}：{inside:?}");
    }
}

/// auto 交給分類器（端點關閉，所以是 `ClassifierFailed`）；bypassPermissions 直接執行。
#[tokio::test]
async fn auto_and_bypass_keep_their_own_behaviour() {
    let auto = gate(PermissionMode::Auto, &NONE, "ls", true).await;
    assert!(matches!(auto, ToolPermission::ClassifierFailed(_)), "{auto:?}");
    let inside = gate(PermissionMode::Auto, &NONE, "ls", false).await;
    assert!(allowed(&inside), "對照：{inside:?}");
    let bypass = gate(PermissionMode::BypassPermissions, &NONE, "npm test", true).await;
    assert!(allowed(&bypass), "{bypass:?}");
}

/// 只有帶內容且符合命令的規則才免詢問。
#[tokio::test]
async fn broad_allow_rules_do_not_count_outside() {
    for rule in ["Bash", "Bash(*)", "Bash(**)", PARAM] {
        let rules = Rules { allow: &[rule], ..NONE };
        let outside = gate(PermissionMode::Manual, &rules, "npm test", true).await;
        assert!(held(&outside), "{rule}：{outside:?}");
    }
    for rule in ["Bash", "Bash(*)", "Bash(**)"] {
        let inside = gate(PermissionMode::Manual, &Rules { allow: &[rule], ..NONE }, "npm test", false).await;
        assert!(allowed(&inside), "對照 {rule}：{inside:?}");
    }
    for mode in [PermissionMode::Manual, PermissionMode::DontAsk, PermissionMode::Auto] {
        let rules = Rules { allow: &["Bash(npm test *)"], ..NONE };
        let outside = gate(mode, &rules, "npm test a", true).await;
        assert!(allowed(&outside), "{mode:?}：{outside:?}");
    }
}

/// 管制參數的規則優先於 allow 與 bypassPermissions，而且只符合帶有 `true` 的呼叫。
#[tokio::test]
async fn the_parameter_can_be_restricted_by_rules() {
    for rules in [
        Rules { allow: &["Bash(npm *)"], deny: &[PARAM], ..NONE },
        Rules { allow: &["Bash(npm *)"], ask: &[PARAM], ..NONE },
    ] {
        for mode in [PermissionMode::Manual, PermissionMode::BypassPermissions] {
            let outside = gate(mode, &rules, "npm test", true).await;
            assert!(held(&outside), "{mode:?}：{outside:?}");
            let inside = gate(mode, &rules, "npm test", false).await;
            assert!(allowed(&inside), "對照 {mode:?}：{inside:?}");
        }
    }
}

#[test]
fn deny_comes_before_ask_and_ask_before_allow() {
    let mut settings = Settings::default();
    let allow = || RuleDecision::Allow("Bash(npm *)".to_string());
    let denied = || RuleDecision::Deny("Bash(rm *)".to_string());
    assert_eq!(restrict(allow(), &settings), allow());
    settings.permissions.ask = vec![PARAM.to_string()];
    assert_eq!(restrict(allow(), &settings), RuleDecision::Ask(PARAM.to_string()));
    assert_eq!(restrict(denied(), &settings), denied(), "其他 deny 規則不得被 ask 蓋過");
    settings.permissions.deny = vec![PARAM.to_string()];
    assert_eq!(restrict(allow(), &settings), RuleDecision::Deny(PARAM.to_string()));
    let asked = RuleDecision::Ask("Bash(npm *)".to_string());
    assert_eq!(restrict(asked, &settings), RuleDecision::Deny(PARAM.to_string()));
}

/// REQ-401：冒號兩側的空白忽略。
#[test]
fn spaced_parameter_rule_still_controls_the_sandbox() {
    assert!(controls_sandbox("dangerouslyDisableSandbox : true"));
    assert!(!controls_sandbox("dangerouslyDisableSandbox:false"));
    assert!(!controls_sandbox("git status"));
}
