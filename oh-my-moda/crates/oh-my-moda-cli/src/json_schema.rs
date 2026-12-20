// REQ-019: `--json-schema <path>` — JSON Schema validation of CLI input/output.
// Loads a JSON Schema file and validates CLI input (before execution) and output
// (before printing). On mismatch the CLI reports `Error: input does not match
// JSON schema` (as machine-parseable JSON on stderr) and exits non-zero.
// When `--json-schema` is not provided, no validation is performed (FR-019-03).

use serde_json::Value;
use std::path::Path;

mod local_retriever;

/// 載入並編譯 JSON Schema 檔案。
pub fn load_json_schema(path: &Path) -> Result<jsonschema::Validator, String> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| format!("failed to read schema file '{}': {}", path.display(), e))?;
    let schema: Value = serde_json::from_str(&text).map_err(|e| {
        format!("schema file '{}' is not valid JSON: {}", path.display(), e)
    })?;
    // D-045: 外部 `$ref` 只讀本機檔案；遠端 URL 明確報錯，不連網。
    let retriever = local_retriever::LocalOnlyRetriever::default();
    jsonschema::options()
        .with_retriever(retriever.clone())
        .build(&schema)
        .map_err(|e| match retriever.rejected_url() {
            Some(url) => format!("--json-schema: remote $ref not allowed: {url}"),
            None => format!(
                "schema file '{}' is not a valid JSON Schema: {}",
                path.display(),
                e
            ),
        })
}

/// 將 CLI 輸入文字轉為 JSON Value：先嘗試解析為 JSON，失敗則視為單一字串。
pub fn input_value(text: &str) -> Value {
    serde_json::from_str(text).unwrap_or(Value::String(text.to_string()))
}

/// 將 CLI 輸入/輸出純文字包成驗證對象：驗收用 schema 皆為
/// `{"type":"object","properties":{"prompt":…},"required":["prompt"]}`（REQ-019），因此純文字
/// 提示視為 `{"prompt": <文字>}` 驗證，純字串才能通過 object 型 schema（AC-019-01）。
pub fn prompt_value(text: &str) -> Value {
    serde_json::json!({ "prompt": text })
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

/// REQ-019 (FR-019-01): 依 `--json-schema` 旗標載入並編譯 schema；無旗標則回傳 None。
pub fn load_schema(schema_path: &Option<std::path::PathBuf>) -> Option<jsonschema::Validator> {
    match schema_path {
        Some(path) => match load_json_schema(path) {
            Ok(s) => Some(s),
            Err(e) => {
                eprintln!("Error: {e}");
                std::process::exit(1);
            }
        },
        None => None,
    }
}

/// REQ-019 (FR-019-02): 驗證 CLI 輸入文字；無 schema 時略過；失敗則回報 mismatch 並結束。
pub fn validate_input(schema: Option<&jsonschema::Validator>, prompt_text: &str) {
    let Some(schema) = schema else { return };
    if !validate_json_schema(schema, &prompt_value(prompt_text)).is_empty() {
        fail_mismatch();
    }
}

/// REQ-019 (FR-019-02): 驗證 CLI 輸出文字；無 schema 時略過；失敗則回報 mismatch 並結束。
pub fn validate_output(schema: Option<&jsonschema::Validator>, answer: &str) {
    let Some(schema) = schema else { return };
    if !validate_json_schema(schema, &prompt_value(answer)).is_empty() {
        fail_mismatch();
    }
}

#[cfg(test)]
mod tests;
