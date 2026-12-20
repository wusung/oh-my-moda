use crate::tool::Tool;
use async_trait::async_trait;
use serde_json::{json, Value};
use std::any::Any;
use std::fs;
use std::path::Path;

/// A tool for performing precise string replacement in existing files.
pub struct EditTool;

impl EditTool {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl Tool for EditTool {
    fn name(&self) -> &'static str {
        "edit"
    }

    fn description(&self) -> &'static str {
        "Replace a specific string in a file with another string. Prefer over bash sed for precise text replacement."
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "path": {
                    "type": "string",
                    "description": "The file path to edit"
                },
                "old_string": {
                    "type": "string",
                    "description": "The string to replace"
                },
                "new_string": {
                    "type": "string",
                    "description": "The string to replace with"
                }
            },
            "required": ["path", "old_string", "new_string"]
        })
    }

    async fn invoke(&self, args: Value) -> anyhow::Result<Value> {
        let path = args.get("path")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow::anyhow!("Missing or invalid 'path' argument"))?;
        let old_string = args.get("old_string")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow::anyhow!("Missing or invalid 'old_string' argument"))?;
        let new_string = args.get("new_string")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow::anyhow!("Missing or invalid 'new_string' argument"))?;

        let path = Path::new(path);

        // Check if file exists
        if !path.exists() {
            return Err(anyhow::anyhow!("File does not exist: {}", path.display()));
        }

        if old_string.is_empty() {
            return Err(anyhow::anyhow!("'old_string' must not be empty"));
        }

        // Read and normalize: strip BOM, unify line endings to \n.
        let (content, has_crlf) = read_normalized(path)?;

        // Count occurrences: 0 -> not found, >1 -> ambiguous (refuse to guess).
        let occurrences = content.matches(old_string).count();
        match occurrences {
            0 => Err(anyhow::anyhow!("String not found in file: {}", old_string)),
            1 => {
                let updated = content.replacen(old_string, new_string, 1);
                write_preserving(path, &updated, has_crlf)?;
                Ok(json!({ "success": true }))
            }
            n => Err(anyhow::anyhow!(
                "String not unique in file: '{}' occurs {} times; provide a longer, unique old_string",
                old_string,
                n
            )),
        }
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// 讀取檔案並正規化：移除 BOM，將 \r\n/\r 統一為 \n。
/// 回傳 (正規化後的內容，原始檔案是否使用 CRLF 換行)。
fn read_normalized(path: &Path) -> anyhow::Result<(String, bool)> {
    let bytes = fs::read(path)?;
    let bytes = strip_bom(&bytes);
    let content = String::from_utf8(bytes)?;
    let has_crlf = content.contains("\r\n");
    let content = content.replace("\r\n", "\n").replace('\r', "\n");
    Ok((content, has_crlf))
}

/// 將內容寫回檔案，保留原始換行風格（CRLF 檔案寫回 CRLF）。
fn write_preserving(path: &Path, content: &str, has_crlf: bool) -> anyhow::Result<()> {
    let out = if has_crlf {
        content.replace('\n', "\r\n")
    } else {
        content.to_string()
    };
    fs::write(path, out)?;
    Ok(())
}

/// 移除開頭的 BOM（UTF-8 / UTF-16 LE / UTF-16 BE），回傳去 BOM 後的位元組。
fn strip_bom(bytes: &[u8]) -> Vec<u8> {
    if bytes.len() >= 3 && bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
        return bytes[3..].to_vec();
    }
    if bytes.len() >= 2 && bytes.starts_with(&[0xFF, 0xFE]) {
        return bytes[2..].to_vec();
    }
    if bytes.len() >= 2 && bytes.starts_with(&[0xFE, 0xFF]) {
        return bytes[2..].to_vec();
    }
    bytes.to_vec()
}

#[cfg(test)]
mod tests;





