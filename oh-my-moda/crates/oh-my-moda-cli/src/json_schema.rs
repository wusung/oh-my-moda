//! `--json-schema <schema>`（SA-310／REQ-019 FR-019-01、02）：解析並檢查使用者的 JSON Schema。

use serde_json::Value;
use std::path::Path;

mod local_retriever;

/// 值是 JSON 字串。過渡期也接受檔案路徑：值不是合法 JSON、但有這個檔案時讀檔，並印出棄用警告。
/// 錯誤訊息不含 `Error: ` 前綴。
pub fn parse_schema(value: &str) -> Result<(Value, jsonschema::Validator), String> {
    let schema: Value = match serde_json::from_str(value) {
        Ok(schema) => schema,
        Err(_) if Path::new(value).is_file() => {
            eprintln!("warning: --json-schema with a file path is deprecated and will be removed in the next minor version; pass the JSON itself: --json-schema \"$(cat <file>)\"");
            let text = std::fs::read_to_string(value).map_err(|e| format!("--json-schema: cannot read the schema file: {e}"))?;
            serde_json::from_str(&text).map_err(not_json)?
        }
        Err(e) => return Err(not_json(e)),
    };
    if !schema.is_object() {
        return Err("--json-schema must be a JSON object".to_string());
    }
    let validator = compile(&schema)?;
    Ok((schema, validator))
}

fn not_json(e: serde_json::Error) -> String {
    format!("--json-schema is not valid JSON: {e}")
}

/// 外部 `$ref` 只讀本機檔案；遠端網址明確報錯，不連網（D-045）。
fn compile(schema: &Value) -> Result<jsonschema::Validator, String> {
    let retriever = local_retriever::LocalOnlyRetriever::default();
    jsonschema::options().with_retriever(retriever.clone()).build(schema).map_err(|e| match retriever.rejected_url() {
        Some(url) => format!("--json-schema: remote $ref not allowed: {url}"),
        None => format!("--json-schema is not a valid JSON Schema: {e}"),
    })
}

#[cfg(test)]
mod tests;
