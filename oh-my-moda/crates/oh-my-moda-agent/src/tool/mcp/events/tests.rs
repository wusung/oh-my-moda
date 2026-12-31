use super::*;
use serde_json::json;

impl McpEventsTool {
    /// 沒有任何伺服器的工具；`loop_/event_gate/tests.rs` 也使用。
    pub(crate) fn without_servers() -> Self {
        Self(Arc::new(McpSession::new(Default::default(), Default::default(), false, false, 100, Default::default())))
    }
}

#[test]
fn parse_subscribe_valid() {
    let args = json!({
        "server": "ci",
        "event": "build.finished",
        "arguments": {"branch": "main"},
        "description": "builds of main",
        "timeout_ms": 5000
    });
    let p = parse_subscribe(&args).unwrap();
    assert_eq!(p.server, "ci");
    assert_eq!(p.event, "build.finished");
    assert_eq!(p.arguments, json!({"branch": "main"}));
    assert_eq!(p.description, "builds of main");
    assert_eq!(p.timeout_ms, Some(5000));
}

#[test]
fn parse_subscribe_defaults_arguments_and_timeout() {
    let args = json!({"server": "ci", "event": "build.finished", "description": "x", "timeout_ms": null});
    let p = parse_subscribe(&args).unwrap();
    assert_eq!(p.arguments, json!({}));
    assert_eq!(p.timeout_ms, None);
}

#[test]
fn parse_subscribe_missing_event() {
    let args = json!({"server": "ci", "description": "x"});
    assert_eq!(
        parse_subscribe(&args).unwrap_err(),
        "event must be a non-empty string"
    );
}

#[test]
fn parse_subscribe_event_not_string() {
    let args = json!({"server": "ci", "event": 7, "description": "x"});
    assert_eq!(
        parse_subscribe(&args).unwrap_err(),
        "event must be a non-empty string"
    );
}

#[test]
fn parse_subscribe_event_empty() {
    let args = json!({"server": "ci", "event": "", "description": "x"});
    assert_eq!(
        parse_subscribe(&args).unwrap_err(),
        "event must be a non-empty string"
    );
}

#[test]
fn parse_subscribe_missing_server() {
    let args = json!({"event": "build.finished", "description": "x"});
    assert_eq!(
        parse_subscribe(&args).unwrap_err(),
        "subscribing to an event needs server and description"
    );
}

#[test]
fn parse_subscribe_missing_description() {
    let args = json!({"server": "ci", "event": "build.finished"});
    assert_eq!(
        parse_subscribe(&args).unwrap_err(),
        "subscribing to an event needs server and description"
    );
}

#[test]
fn parse_subscribe_blank_server_and_description() {
    let args = json!({"server": "  ", "event": "build.finished", "description": "   "});
    assert_eq!(
        parse_subscribe(&args).unwrap_err(),
        "subscribing to an event needs server and description"
    );
}

#[test]
fn parse_subscribe_arguments_not_object() {
    let args = json!({"server": "ci", "event": "build.finished", "arguments": "nope", "description": "x"});
    assert_eq!(parse_subscribe(&args).unwrap_err(), "arguments must be an object");
}

#[test]
fn parse_subscribe_timeout_zero() {
    let args = json!({"server": "ci", "event": "build.finished", "arguments": {}, "description": "x", "timeout_ms": 0});
    assert_eq!(parse_subscribe(&args).unwrap_err(), "timeout_ms must be a positive integer");
}

#[test]
fn parse_subscribe_timeout_negative() {
    let args = json!({"server": "ci", "event": "build.finished", "arguments": {}, "description": "x", "timeout_ms": -1});
    assert_eq!(parse_subscribe(&args).unwrap_err(), "timeout_ms must be a positive integer");
}

#[test]
fn parse_subscribe_timeout_float() {
    let args = json!({"server": "ci", "event": "build.finished", "arguments": {}, "description": "x", "timeout_ms": 1.5});
    assert_eq!(parse_subscribe(&args).unwrap_err(), "timeout_ms must be a positive integer");
}

#[test]
fn parse_subscribe_timeout_string() {
    let args = json!({"server": "ci", "event": "build.finished", "arguments": {}, "description": "x", "timeout_ms": "5"});
    assert_eq!(parse_subscribe(&args).unwrap_err(), "timeout_ms must be a positive integer");
}

#[test]
fn subscribe_loss_always_ask_for_subscribe() {
    let params = SubParams {
        server: "ci".into(),
        event: "build.finished".into(),
        arguments: json!({"branch": "main"}),
        description: "builds of main".into(),
        timeout_ms: Some(5000),
    };
    let loss = subscribe_loss(&params);
    assert!(loss.always_ask);
    assert!(loss.text.starts_with("Claude wants to subscribe to build.finished"));
    assert!(loss.text.contains("Server: ci"));
    assert!(loss.text.contains("Description: builds of main"));
    assert!(loss.text.contains("Arguments: {\"branch\":\"main\"}"));
}

#[test]
fn subscribe_loss_collapses_controls_to_one_line() {
    let params = SubParams {
        server: "ci".into(),
        event: "build.finished".into(),
        arguments: json!({}),
        description: "line1\nline2\x1b[2J".into(),
        timeout_ms: None,
    };
    let loss = subscribe_loss(&params);
    let desc_line = loss.text.lines().find(|l| l.starts_with("Description:")).unwrap();
    assert!(!desc_line.chars().any(|c| c.is_control()));
    assert!(!desc_line.contains('\n'));
    assert!(desc_line.contains("line1 line2"));
}

#[test]
fn subscribe_loss_chinese_shown_as_is() {
    let params = SubParams {
        server: "ci".into(),
        event: "build.finished".into(),
        arguments: json!({}),
        description: "主建構完成".into(),
        timeout_ms: None,
    };
    let loss = subscribe_loss(&params);
    assert!(loss.text.contains("主建構完成"));
}

#[test]
fn subscribe_loss_none_for_listing() {
    // loss 只對帶 event 的訂閱有值；列出回 None，由 invoke 直接執行。
    let tool = McpEventsTool::without_servers();
    assert!(tool.loss(&json!({})).is_none());
    assert!(tool.loss(&json!({"server": "ci"})).is_none());
    assert!(tool.loss(&json!({"event": null})).is_none());
}

#[test]
fn auto_ask_matches_loss() {
    let args = json!({"server": "ci", "event": "build.finished", "arguments": {}, "description": "x"});
    let tool = McpEventsTool::without_servers();
    let loss = tool.loss(&args).unwrap();
    assert_eq!(tool.auto_ask(&args), Some(loss.clone()));
    assert!(loss.always_ask);
    // 列出時 auto_ask 也是 None。
    assert!(tool.auto_ask(&json!({})).is_none());
}

/// 參數裡的 C1 控制字元與雙向控制字元不進入核准畫面；中文維持原樣。
#[test]
fn arguments_are_safe_to_print() {
    let args = json!({"server": "ci", "event": "e", "description": "x", "arguments": {"分支": "main\u{9b}2J\u{202e}"}});
    let text = McpEventsTool::without_servers().loss(&args).unwrap().text;
    let line = text.lines().last().unwrap();
    assert!(line.starts_with("Arguments: ") && line.contains("分支") && line.contains("main"), "{line:?}");
    assert!(!line.contains(['\u{9b}', '\u{202e}']), "{line:?}");
}

/// 沒有核准、或核准的是另一份內容時不訂閱；對照：核准相符時才走到檢查伺服器。
#[tokio::test]
async fn only_the_approved_subscription_goes_ahead() {
    let tool = McpEventsTool::without_servers();
    let args = json!({"server": "ci", "event": "build.finished", "description": "x"});
    let mut other = args.clone();
    other["event"] = json!("deploy.finished");
    let error = |r: Result<Value>| r.unwrap_err().to_string();
    let needs = "subscribing to an event needs user approval";
    assert_eq!(error(tool.invoke(args.clone()).await), needs);
    assert_eq!(error(tool.invoke_approved(args.clone(), None).await), needs);
    let mismatch = error(tool.invoke_approved(args.clone(), tool.loss(&other).as_ref()).await);
    assert_eq!(mismatch, "subscription approval does not match the requested parameters");
    let approved = error(tool.invoke_approved(args.clone(), tool.loss(&args).as_ref()).await);
    assert!(!approved.contains("approval"), "{approved}");
    // 參數不合規：直接說明錯誤，不詢問。
    let invalid = json!({"server": "ci", "event": "build.finished"});
    assert!(tool.loss(&invalid).is_none());
    assert_eq!(error(tool.invoke(invalid).await), "subscribing to an event needs server and description");
}
