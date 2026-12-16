// REQ-019: `--json-schema <path>` — JSON Schema validation of CLI input/output.
// Loads a JSON Schema file and validates CLI input (before execution) and output
// (before printing). On mismatch the CLI reports `Error: input does not match
// JSON schema` (as machine-parseable JSON on stderr) and exits non-zero.
// When `--json-schema` is not provided, no validation is performed (FR-019-03).

use serde_json::Value;
use std::path::Path;

/// 載入並編譯 JSON Schema 檔案。
pub fn load_json_schema(path: &Path) -> Result<jsonschema::Validator, String> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| format!("failed to read schema file '{}': {}", path.display(), e))?;
    let schema: Value = serde_json::from_str(&text).map_err(|e| {
        format!("schema file '{}' is not valid JSON: {}", path.display(), e)
    })?;
    jsonschema::Validator::new(&schema).map_err(|e| {
        format!(
            "schema file '{}' is not a valid JSON Schema: {}",
            path.display(),
            e
        )
    })
}

/// 將 CLI 輸入文字轉為 JSON Value：先嘗試解析為 JSON，失敗則視為單一字串。
pub fn input_value(text: &str) -> Value {
    serde_json::from_str(text).unwrap_or(Value::String(text.to_string()))
}

/// 驗證一個值是否符合 schema；回傳錯誤訊息列表（空則通過）。
pub fn validate_json_schema(schema: &jsonschema::Validator, value: &Value) -> Vec<String> {
    match schema.validate(value) {
        Ok(()) => Vec::new(),
        Err(e) => vec![e.to_string()],
    }
}

/// `--json-schema` 驗證失敗時的統一錯誤訊息（FR-019-02 / AC-019-02）。
pub(crate) const MISMATCH_MESSAGE: &str = "Error: input does not match JSON schema";

/// 印出機器可解析的 JSON 錯誤並以非零退出碼結束。
pub fn fail_mismatch() -> ! {
    let payload = serde_json::json!({ "error": MISMATCH_MESSAGE });
    eprintln!("{}", payload);
    std::process::exit(1);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn string_schema_accepts_plain_text() {
        let schema: Value = serde_json::from_str(r#"{"type": "string"}"#).unwrap();
        let compiled = jsonschema::Validator::new(&schema).unwrap();
        let value = input_value("test");
        assert!(validate_json_schema(&compiled, &value).is_empty());
    }

    #[test]
    fn object_schema_rejects_plain_text() {
        let schema: Value = serde_json::from_str(r#"{"type": "object"}"#).unwrap();
        let compiled = jsonschema::Validator::new(&schema).unwrap();
        let value = input_value("test");
        assert!(!validate_json_schema(&compiled, &value).is_empty());
    }

    #[test]
    fn required_field_missing() {
        let schema: Value =
            serde_json::from_str(r#"{"type": "object", "required": ["msg"]}"#).unwrap();
        let compiled = jsonschema::Validator::new(&schema).unwrap();
        let value: Value = serde_json::from_str(r#"{}"#).unwrap();
        assert!(!validate_json_schema(&compiled, &value).is_empty());
    }

    #[test]
    fn type_mismatch() {
        let schema: Value =
            serde_json::from_str(r#"{"type": "object", "properties": {"n": {"type": "integer"}}}"#)
                .unwrap();
        let compiled = jsonschema::Validator::new(&schema).unwrap();
        let value: Value = serde_json::from_str(r#"{"n": "not-a-number"}"#).unwrap();
        assert!(!validate_json_schema(&compiled, &value).is_empty());
    }
}
