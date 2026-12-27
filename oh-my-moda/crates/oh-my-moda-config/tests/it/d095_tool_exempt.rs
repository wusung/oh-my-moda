//! D-095：Manual 模式下 `requires_permission=false` 的工具（todowrite 等）歸 ReadOnly、
//! 不逐次詢問；settings deny 規則仍優先擋免權限工具。
//! classify_tool 與 decide 為 pub 純函式，以整合測試覆蓋，避免擴大 src/ 內測試檔行數。

use oh_my_moda_config::permission::{classify_tool, decide, ToolClass, Decision};
use oh_my_moda_config::permission_rules::RuleDecision;
use oh_my_moda_config::settings::{PermissionMode, PermissionPrompts};
use serde_json::json;
use std::path::PathBuf;

fn cwd() -> PathBuf {
    PathBuf::from("/work/proj")
}

fn home() -> PathBuf {
    PathBuf::from("/home/tester")
}

#[test]
fn d095_classify_tool_exempt_is_readonly() {
    let args = json!({});
    let cwd = cwd();
    let home = home();
    assert_eq!(
        classify_tool("todowrite", &args, &cwd, Some(&home), false),
        ToolClass::ReadOnly
    );
    assert_eq!(
        classify_tool("unknown_tool", &args, &cwd, Some(&home), false),
        ToolClass::ReadOnly
    );
}

#[test]
fn d095_manual_exempt_tool_not_prompted() {
    assert_eq!(
        decide(
            PermissionMode::Manual,
            PermissionPrompts::User,
            true,
            ToolClass::ReadOnly,
            &RuleDecision::Unmatched,
            false,
            None,
            "TodoWrite(create)",
        ),
        Decision::Allow
    );
}

#[test]
fn d095_deny_still_blocks_exempt_tool() {
    match decide(
        PermissionMode::Manual,
        PermissionPrompts::User,
        true,
        ToolClass::ReadOnly,
        &RuleDecision::Deny("TodoWrite(create)".to_string()),
        false,
        None,
        "TodoWrite(create)",
    ) {
        Decision::Deny { reason } => assert!(reason.contains("denied by settings")),
        other => panic!("deny 規則必須擋免權限工具，實際: {other:?}"),
    }
}
