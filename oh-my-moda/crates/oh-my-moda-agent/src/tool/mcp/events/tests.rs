use super::*;
use serde_json::json;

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
    let args = json!({"server": "ci", "event": "build.finished", "description": "x"});
    let p = parse_subscribe(&args).unwrap();
    assert_eq!(p.arguments, json!({}));
    assert_eq!(p.timeout_ms, None);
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
fn subscribe_loss_always_ask_for_subscribe() {
    let args = json!({"server": "ci", "event": "build.finished", "arguments": {"branch": "main"}, "description": "builds of main"});
    let loss = subscribe_loss(&args).unwrap();
    assert!(loss.always_ask);
    assert!(loss.text.starts_with("Claude wants to subscribe to build.finished"));
    assert!(loss.text.contains("Server: ci"));
    assert!(loss.text.contains("Description: builds of main"));
    assert!(loss.text.contains("Arguments: {\"branch\":\"main\"}"));
}

#[test]
fn subscribe_loss_none_for_listing() {
    assert!(subscribe_loss(&json!({})).is_none());
    assert!(subscribe_loss(&json!({"server": "ci"})).is_none());
    assert!(subscribe_loss(&json!({"event": null})).is_none());
}

#[test]
fn subscribe_loss_none_for_invalid_subscribe() {
    let args = json!({"event": "build.finished", "description": "x"});
    assert!(subscribe_loss(&args).is_none());
}
