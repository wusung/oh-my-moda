//! SA-393 第 3 個 commit：`mcp_run` 單元測試。

use crate::subagent::mcp_run::zero_tools_text;

#[test]
fn zero_tools_text_contains_agent_name() {
    let text = zero_tools_text("my-agent");
    assert!(text.contains("my-agent"));
    assert!(text.contains("would be spawned with zero tools"));
    assert!(text.contains("refusing"));
}
