use super::*;
use crate::tool::Tool;
use serde_json::json;

#[test]
fn definition_matches_claude_code() {
    let schema = AskUserQuestion.input_schema();
    assert!(AskUserQuestion.description().starts_with("Use this tool only when you are blocked on a decision"));
    assert_eq!((&schema["type"], &schema["required"]), (&json!("object"), &json!(["questions"])));
    assert_eq!((&schema["properties"]["questions"]["minItems"], &schema["properties"]["questions"]["maxItems"]), (&json!(1), &json!(4)));
    assert!(schema.get("$schema").is_none());
    assert!(!AskUserQuestion.requires_permission() && AskUserQuestion.read_only_hint());
}

/// 參數錯誤在檢查終端之前就回報，不顯示提問。
#[tokio::test]
async fn bad_arguments_are_reported_first() {
    let error = AskUserQuestion.invoke(json!({"questions": []})).await.unwrap_err().to_string();
    assert_eq!(error, "questions: expected 1 to 4 items, got 0");
}
