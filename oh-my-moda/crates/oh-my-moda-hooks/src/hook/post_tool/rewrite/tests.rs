use super::super::FAILURE;
use super::*;
use serde_json::json;

fn inside(event: &str, fields: Value) -> Value {
    let mut fields = fields;
    fields["hookEventName"] = json!(event);
    json!({"hookSpecificOutput": fields})
}

/// `null` 也算有給：MCP 工具以它表示沒有輸出。
#[test]
fn sa346_the_field_is_found_in_the_right_place() {
    let found = |fields: Value| find(SUCCESS, &inside(SUCCESS, fields).to_string());
    assert_eq!(found(json!({"updatedToolOutput": "A"})), Some((ANY_TOOL, Ok(json!("A")))));
    assert_eq!(found(json!({"updatedToolOutput": null})), Some((ANY_TOOL, Ok(Value::Null))));
    assert_eq!(found(json!({"updatedMCPToolOutput": "B"})), Some((MCP_ONLY, Ok(json!("B")))));
    assert_eq!(found(json!({"updatedMCPToolOutput": "B", "updatedToolOutput": "A"})), Some((ANY_TOOL, Ok(json!("A")))));
    assert_eq!(found(json!({"additionalContext": "C"})), None);
    assert_eq!(find(SUCCESS, "updatedToolOutput"), None);
}

#[test]
fn sa346_misplaced_fields_are_refused_without_their_value() {
    let fields = || json!({"updatedToolOutput": "SECRET"});
    let mut invalid = inside(SUCCESS, fields());
    invalid["continue"] = json!("SECRET");
    let cases = [
        (SUCCESS, fields().to_string(), "inside hookSpecificOutput"),
        (SUCCESS, json!({"updatedMCPToolOutput": "SECRET"}).to_string(), "inside hookSpecificOutput"),
        (SUCCESS, inside("PreToolUse", fields()).to_string(), "hookEventName must be \"PostToolUse\""),
        (SUCCESS, json!({"hookSpecificOutput": fields()}).to_string(), "hookEventName must be \"PostToolUse\""),
        (SUCCESS, format!("log {}", inside(SUCCESS, fields())), "not a single JSON object"),
        (SUCCESS, invalid.to_string(), "another field"),
        (FAILURE, inside(FAILURE, fields()).to_string(), "failed tool call"),
        (FAILURE, fields().to_string(), "failed tool call"),
    ];
    for (event, stdout, want) in cases {
        let (field, result) = find(event, &stdout).unwrap();
        let text = ignored(event, "check", field, &result.unwrap_err());
        assert!(text.starts_with(&format!("warning: {event} hook [check]: {field} is ignored: ")), "{text}");
        assert!(text.contains(want) && !text.contains("SECRET"), "{text}");
    }
}
