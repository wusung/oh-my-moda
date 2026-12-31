use super::*;
use serde_json::{Map, Value};
use serde_json::json;

fn obj(pairs: &[(&str, Value)]) -> Value {
    let mut m = Map::new();
    for (k, v) in pairs {
        m.insert(k.to_string(), v.clone());
    }
    Value::Object(m)
}

#[test]
fn parse_keeps_valid_event_groups() {
    let value = obj(&[
        ("PreToolUse", json!([{"hooks": [{"type": "command", "command": "echo hi"}]}])),
    ]);
    let parsed = AgentHooks::parse(&value, "agent.md").unwrap();
    assert_eq!(parsed.groups.len(), 1);
    assert_eq!(parsed.groups[0].0, "PreToolUse");
    assert!(parsed.warnings.is_empty());
}

#[test]
fn parse_not_an_object_is_err() {
    let err = AgentHooks::parse(&Value::String("hello".into()), "agent.md").unwrap_err();
    assert!(err.contains("hooks 必須是物件"), "{err}");
}

#[test]
fn parse_pre_tool_use_format_error_is_err() {
    // PreToolUse / PermissionRequest 是守門事件，格式錯誤使整份不可用。
    let value = obj(&[("PreToolUse", json!("not an array"))]);
    let err = AgentHooks::parse(&value, "agent.md").unwrap_err();
    assert!(!err.is_empty(), "{err}");
}

#[test]
fn parse_unknown_event_skipped_but_other_kept() {
    let value = obj(&[
        ("NoSuchEvent", json!([{"hooks": [{"type": "command", "command": "x"}]}])),
        ("PreToolUse", json!([{"hooks": [{"type": "command", "command": "y"}]}])),
    ]);
    let parsed = AgentHooks::parse(&value, "agent.md").unwrap();
    assert_eq!(parsed.groups.len(), 1);
    assert_eq!(parsed.groups[0].0, "PreToolUse");
    assert_eq!(parsed.warnings.len(), 1);
}

#[test]
fn parse_stop_has_warning_and_is_not_kept() {
    let value = obj(&[
        ("Stop", json!([{"hooks": [{"type": "command", "command": "echo stop"}]}])),
        ("PreToolUse", json!([{"hooks": [{"type": "command", "command": "echo hi"}]}])),
    ]);
    let parsed = AgentHooks::parse(&value, "agent.md").unwrap();
    assert_eq!(parsed.groups.len(), 1);
    assert_eq!(parsed.groups[0].0, "PreToolUse");
    assert!(parsed.warnings.iter().any(|w| w.contains("hooks.Stop 目前不會執行")), "{:?}", parsed.warnings);
    // 警告不含命令內容。
    assert!(!parsed.warnings.iter().any(|w| w.contains("echo stop")), "{:?}", parsed.warnings);
}

#[test]
fn parse_problem_warning_contains_no_command_content() {
    // `hooks.PreToolUse` 必須是陣列；非陣列產生問題警告，不含命令內容。
    let value = obj(&[("PreToolUse", json!("not an array"))]);
    // PreToolUse 是守門事件，格式錯誤直接 Err，不產生問題警告。改用非守門但格式錯誤的事件：PostToolUse。
    let value = obj(&[("PostToolUse", json!("not an array"))]);
    let parsed = AgentHooks::parse(&value, "agent.md").unwrap();
    assert!(parsed.groups.is_empty());
    assert!(parsed.warnings.iter().any(|w| w.contains("必須是陣列")), "{:?}", parsed.warnings);
    assert!(!parsed.warnings.iter().any(|w| w.contains("not an array")), "{:?}", parsed.warnings);
}

#[test]
fn parse_stop_empty_has_no_warning() {
    let value = obj(&[("Stop", json!([]))]);
    let parsed = AgentHooks::parse(&value, "agent.md").unwrap();
    assert!(parsed.groups.is_empty());
    assert!(parsed.warnings.is_empty(), "{:?}", parsed.warnings);
}
