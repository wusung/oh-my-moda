use super::*;

#[test]
fn schema_matches_the_accepted_arguments() {
    let schema = ExitWorktreeTool::new().input_schema();
    assert_eq!(schema["required"], json!(["action"]));
    assert_eq!(schema["additionalProperties"], json!(false));
    for action in schema["properties"]["action"]["enum"].as_array().unwrap() {
        assert!(Args::parse(&json!({"action": action})).is_ok_and(|args| !args.discard_changes));
        assert!(Args::parse(&json!({"action": action, "discard_changes": true})).is_ok_and(|args| args.discard_changes));
    }
}

#[test]
fn other_arguments_are_rejected() {
    for args in [
        json!({}),
        json!(null),
        json!([]),
        json!({"action": "Keep"}),
        json!({"action": ["keep"]}),
        json!({"action": "keep", "foo": 1}),
        json!({"action": "remove", "discard_changes": null}),
        json!({"action": "remove", "discard_changes": 1}),
    ] {
        let error = Args::parse(&args).err().unwrap_or_else(|| panic!("{args}")).to_string();
        assert!(error.contains(NOTHING_DONE), "{args}：{error}");
    }
}
