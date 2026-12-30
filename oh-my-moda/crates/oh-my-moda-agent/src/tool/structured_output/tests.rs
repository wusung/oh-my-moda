use super::*;
use crate::tool::Tool;
use serde_json::json;

fn tool() -> (StructuredOutputTool, StructuredResult) {
    let schema = json!({"type": "object", "properties": {"n": {"type": "integer"}}, "required": ["n"]});
    let validator = jsonschema::validator_for(&schema).unwrap();
    let result = StructuredResult::default();
    (StructuredOutputTool::new(schema, validator, result.clone()), result)
}

#[tokio::test]
async fn valid_output_is_kept_and_a_later_mismatch_does_not_erase_it() {
    let (tool, result) = tool();
    assert_eq!(result.get(), None);
    assert_eq!(tool.invoke(json!({"n": 1})).await.unwrap(), ACCEPTED);
    assert!(tool.invoke(json!({"n": "x"})).await.is_err());
    assert_eq!(result.get(), Some(json!({"n": 1})));
}

#[tokio::test]
async fn mismatch_names_the_field() {
    let (tool, result) = tool();
    let nested = tool.invoke(json!({"n": "x"})).await.unwrap_err().to_string();
    assert!(nested.starts_with("Output does not match required schema: /n: "), "{nested}");
    let missing = tool.invoke(json!({})).await.unwrap_err().to_string();
    assert!(missing.starts_with("Output does not match required schema: /: "), "{missing}");
    assert_eq!(result.get(), None);
}

#[tokio::test]
async fn the_fifth_mismatch_ends_the_run() {
    let (tool, _) = tool();
    for _ in 1..MAX_ATTEMPTS {
        assert!(!tool.invoke(json!({})).await.unwrap_err().is::<AttemptsExhausted>());
    }
    let last = tool.invoke(json!({"n": "x"})).await.unwrap_err();
    assert!(last.is::<AttemptsExhausted>());
    let text = last.to_string();
    assert!(text.starts_with("Failed to provide valid structured output after 5 attempts — last StructuredOutput error: Output does not match required schema: /n: "), "{text}");
}

#[test]
fn the_model_gets_plain_text() {
    assert_eq!(result_text(&json!({"error": "bad \"n\""})), "bad \"n\"");
    assert_eq!(result_text(&json!("ok")), "ok");
}

/// 參數不是有效 JSON 時計入不符次數；沒有限制的 schema 也不接受（FR-323-20）。
#[tokio::test]
async fn invalid_json_counts_as_a_mismatch() {
    let schema = json!({"type": "object"});
    let result = StructuredResult::default();
    let tool = StructuredOutputTool::new(schema.clone(), jsonschema::validator_for(&schema).unwrap(), result.clone());
    for n in 1..=MAX_ATTEMPTS {
        let error = tool.invoke(json!({"_raw_arguments": "{bad"})).await.unwrap_err();
        assert!(error.to_string().contains("not valid JSON"), "{error}");
        assert_eq!(error.is::<AttemptsExhausted>(), n == MAX_ATTEMPTS);
    }
    assert_eq!(result.get(), None);
    assert!(tool.invoke(json!({"n": 1})).await.is_ok());
}
