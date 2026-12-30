//! D-307 AC-9：新版 stdio 伺服器的工具清單在會話中變動時，模型會拿到新的清單。
//!
//! 訂閱請求的內容、次數與失敗處理在 `oh-my-moda-mcp` 的 `d307_subscriptions` 測試。

use crate::sa305_support::run;
use serde_json::json;

const SERVER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../oh-my-moda-mcp/tests/fixtures/fake_discover_server.py");

/// 假 server 在第一次呼叫的回覆之後送出變動通知，最晚在第二次呼叫的回覆之前收到。
/// 對照：伺服器宣告 `listChanged: false` 時沒有訂閱，清單不變。
#[test]
fn d307_model_sees_tools_added_during_the_session() {
    for (mode, last) in [("discover_listen", &["mcp__t__echo", "mcp__t__extra"][..]), ("discover_listen_false", &["mcp__t__echo"])] {
        let server = json!({"command": "python3", "args": ["-I", SERVER, mode], "env": {}});
        let call = ("mcp__t__echo", json!({"text": "hi"}));
        let r = run(&[("t", server)], &[call.clone(), call], &["--permission-mode", "bypassPermissions"]);
        assert!(r.ok, "{mode}: {}", r.stderr);
        assert_eq!(r.requests.len(), 3, "{mode}: {}", r.stderr);
        assert!(r.tool_result(2).to_string().contains("hi"), "{mode}: {}", r.tool_result(2));
        // 只看伺服器的工具，不含資源工具。
        let tools = |i: usize| -> Vec<String> { r.mcp_tools(i).into_iter().filter(|name| name.starts_with("mcp__")).collect() };
        assert_eq!(tools(0), ["mcp__t__echo"], "{mode}");
        assert_eq!(tools(2), last, "{mode}");
    }
}
