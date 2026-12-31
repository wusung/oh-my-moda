use super::*;
use serde_json::json;

fn error(value: &str) -> String {
    parse_schema(value).map(|_| ()).unwrap_err()
}

#[test]
fn inline_json_is_compiled() {
    let (schema, validator) = parse_schema(r#"{"type":"object","required":["n"]}"#).unwrap();
    assert_eq!(schema, json!({"type": "object", "required": ["n"]}));
    assert!(validator.is_valid(&json!({"n": 1})));
    assert!(!validator.is_valid(&json!({})));
}

#[test]
fn a_schema_file_is_still_accepted() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("schema.json");
    std::fs::write(&path, r#"{"type":"array"}"#).unwrap();
    assert_eq!(parse_schema(path.to_str().unwrap()).unwrap().0, json!({"type": "array"}));
    std::fs::write(&path, "{bad").unwrap();
    assert!(error(path.to_str().unwrap()).starts_with("--json-schema is not valid JSON: "));
}

#[test]
fn errors_match_claude_code() {
    assert!(error("{bad").starts_with("--json-schema is not valid JSON: "));
    assert!(error("no-such-file.json").starts_with("--json-schema is not valid JSON: "));
    for not_object in ["[1,2]", "true", "1", "\"x\"", "null"] {
        assert_eq!(error(not_object), "--json-schema must be a JSON object");
    }
    assert!(error(r#"{"type":"bogus"}"#).starts_with("--json-schema is not a valid JSON Schema: "));
}
