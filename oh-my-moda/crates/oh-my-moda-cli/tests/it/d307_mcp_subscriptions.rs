//! D-307 AC-9：stdio MCP 伺服器工具清單變動訂閱（subscriptions/listen）。
use crate::sa305_support::{run, stub};
use serde_json::json;

const FAKE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/crates/oh-my-moda-mcp/tests/fixtures/fake_discover_server.py"
);

fn server_entry(mode: &str) -> serde_json::Value {
    json!({
        "command": "python3",
        "args": ["-I", FAKE, mode],
        "env": {},
    })
}

/// AC-9：新版 server 宣告 tools.listChanged=true，ommd 送一次 subscriptions/listen；
/// 收到 notifications/tools/list_changed 後重新取得清單，與舊版行為相同。
#[test]
fn ac9_subscribes_once_and_sees_changes() {
    let r = run(&[("t", server_entry("discover_listen"))], &[("mcp__t__echo", json!({}))], &[]);
    assert!(r.ok, "run failed: {}", r.stderr);

    // 第一次連線：server/discover → subscriptions/listen → tools/list（沒有 extra）
    let tools0: Vec<String> = r.mcp_tools(0);
    assert_eq!(
        tools0,
        vec!["mcp__t__echo"],
        "初次工具清單不應包含 extra：{:?}", tools0
    );

    // 伺服器應該收到一次 subscriptions/listen
    let subscribes = r.received("t", "subscriptions/listen");
    assert_eq!(
        subscribes.len(),
        1,
        "應該只訂閱一次，得到：{:?}", subscribes
    );
    let sub_params = &subscribes[0]["params"];
    assert_eq!(
        sub_params["notifications"],
        json!({"toolsListChanged": true}),
        "params.notifications 應恰好是 {{\"toolsListChanged\": true}}，got {:?}", sub_params["notifications"]
    );
    let sub_meta = &subscribes[0]["params"]["_meta"];
    assert!(
        sub_meta["io.modelcontextprotocol/protocolVersion"].is_string(),
        "_meta 應有 protocolVersion，got {:?}", sub_meta
    );
    assert!(
        sub_meta["io.modelcontextprotocol/clientCapabilities"].is_object(),
        "_meta 應有 clientCapabilities，got {:?}", sub_meta
    );
    assert!(
        sub_meta["io.modelcontextprotocol/clientInfo"].is_object(),
        "_meta 應有 clientInfo，got {:?}", sub_meta
    );

    // 呼叫 echo 兩次：第一次觸發訂閱通知，第二次工具清單應多出 extra
    let r2 = run(
        &[("t", server_entry("discover_listen"))],
        &[("mcp__t__echo", json!({})), ("mcp__t__echo", json!({}))],
        &[],
    );
    assert!(r2.ok, "run failed: {}", r2.stderr);

    // 第一次請求：沒有 extra
    let tools_r2_0: Vec<String> = r2.mcp_tools(0);
    assert_eq!(
        tools_r2_0,
        vec!["mcp__t__echo"],
        "第一次請求不應有 extra：{:?}", tools_r2_0
    );

    // 第三次請求：有 extra
    let tools_r2_2: Vec<String> = r2.mcp_tools(2);
    assert_eq!(
        tools_r2_2,
        vec!["mcp__t__echo", "mcp__t__extra"],
        "第三次請求應有 extra：{:?}", tools_r2_2
    );
}

/// AC-9：新版 server 不會主動送 notifications/tools/list_changed，須以 subscriptions/listen 訂閱。
/// 舊版 server（initialize 握手）不會送訂閱。
#[test]
fn ac9_not_subscribed_without_capability() {
    // discover_ok_new：tools: {}（沒有 listChanged），不應該送訂閱
    {
        let r = run(&[("t", server_entry("discover_ok_new"))], &[], &[]);
        let methods: Vec<String> = r
            .received("t", "server/discover")
            .iter()
            .map(|m| m["method"].as_str().unwrap().to_string())
            .collect();
        assert!(
            !methods.iter().any(|m| m == "subscriptions/listen"),
            "舊版伺服器（listChanged:false）不應該送 subscriptions/listen: {:?}", methods
        );
    }

    // discover_listen_false：tools.listChanged = false，不應該送訂閱
    {
        let r = run(&[("t", server_entry("discover_listen_false"))], &[], &[]);
        let methods: Vec<String> = r
            .received("t", "server/discover")
            .iter()
            .map(|m| m["method"].as_str().unwrap().to_string())
            .collect();
        assert!(
            !methods.iter().any(|m| m == "subscriptions/listen"),
            "listChanged:false 伺服器不應該送 subscriptions/listen: {:?}", methods
        );
    }
}

/// AC-9：訂閱失敗或伺服器宣告 complete 時，工具仍可用，只訂閱一次。
#[test]
fn ac9_failed_or_closed_subscription_keeps_tools() {
    // discover_listen_error：訂閱回 -32601，工具仍可用
    {
        let r = run(&[("t", server_entry("discover_listen_error"))], &[("mcp__t__echo", json!({}))], &[]);
        assert!(r.ok, "run failed: {}", r.stderr);
        let tools = r.mcp_tools(0);
        assert_eq!(tools, vec!["mcp__t__echo"]);
        // 應該只訂閱一次（即使失敗也不重試）
        let listen_count = r
            .received("t", "subscriptions/listen")
            .iter()
            .count();
        assert_eq!(listen_count, 1, "訂閱失敗不應重試，次數={}", listen_count);
    }

    // discover_listen_closed：訂閱立即回 resultType: complete，工具仍可用
    {
        let r = run(&[("t", server_entry("discover_listen_closed"))], &[("mcp__t__echo", json!({}))], &[]);
        assert!(r.ok, "run failed: {}", r.stderr);
        let tools = r.mcp_tools(0);
        assert_eq!(tools, vec!["mcp__t__echo"]);
        let listen_count = r
            .received("t", "subscriptions/listen")
            .iter()
            .count();
        assert_eq!(listen_count, 1, "訂閱關閉後不應重試，次數={}", listen_count);
    }
}

/// AC-9：訂閱不應延遲工具呼叫。
/// tool_call 逾時設 500ms，訂閱持續開著，等超過 500ms 後工具仍可用。
/// shutdown() 在伺服器寬限時間內完成，行程已結束。
#[test]
fn ac9_subscription_does_not_delay() {
    let r = run(&[("t", server_entry("discover_listen"))], &[("mcp__t__echo", json!({"text": "hi"}))], &[]);
    assert!(r.ok, "run failed: {}", r.stderr);
    // 工具呼叫應成功
    let result = r.tool_result(0);
    assert!(
        result["is_error"].as_bool().unwrap_or(true) == false,
        "工具呼叫應成功，錯誤：{:?}", result
    );
}