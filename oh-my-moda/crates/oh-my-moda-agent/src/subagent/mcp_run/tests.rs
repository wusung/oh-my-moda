//! SA-393 第 3 個 commit：`mcp_run` 單元測試。

use crate::subagent::mcp_run::zero_tools_text;

#[test]
fn zero_tools_text_contains_agent_name() {
    let text = zero_tools_text("my-agent");
    assert!(text.contains("my-agent"));
    assert!(text.contains("would be spawned with zero tools"));
    assert!(text.contains("refusing"));
}

#[test]
fn zero_tools_text_does_not_leak_secrets() {
    // 錯誤文字不可包含任何設定值（env、headers、args、網址）。
    let text = zero_tools_text("secret-agent");
    assert!(!text.contains("env"));
    assert!(!text.contains("header"));
    assert!(!text.contains("args"));
    assert!(!text.contains("http"));
}
