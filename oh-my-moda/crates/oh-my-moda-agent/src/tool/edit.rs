use crate::tool::{AccessKind, FileUse, Tool};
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
    fn name(&self) -> String {
        "edit".to_string()
    }

    fn description(&self) -> String {
        "Replace a specific string in a file with another string. Prefer over bash sed for precise text replacement.".to_string()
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

    fn file_use(&self, args: &Value) -> FileUse {
        FileUse::path(AccessKind::Write, "path", args)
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
        let (content, has_crlf, bom) = read_normalized(path)?;

        // old_string / new_string 與檔案內容做相同的換行正規化（AGENTS.md §4.1 B.2：
        // 逐字複製 Read 輸出（含 \r\n）作為 old_string 時，仍須能比對成功）。
        let old_string = normalize_line_endings(old_string);
        let new_string = normalize_line_endings(new_string);

        // Count occurrences: 0 -> not found, >1 -> ambiguous (refuse to guess).
        let occurrences = content.matches(&old_string).count();
        match occurrences {
            0 => Err(anyhow::anyhow!("String not found in file: {}", old_string)),
            1 => {
                let updated = content.replacen(&old_string, &new_string, 1);
                write_preserving(path, &updated, has_crlf, bom.as_deref())?;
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
/// 回傳 (正規化後的內容，原始檔案是否使用 CRLF 換行，偵測到的 BOM 位元組)。
fn read_normalized(path: &Path) -> anyhow::Result<(String, bool, Option<Vec<u8>>)> {
    let bytes = fs::read(path)?;
    let bom = detect_bom(&bytes);
    let bytes = strip_bom(&bytes);
    let content = String::from_utf8(bytes)?;
    let has_crlf = content.contains("\r\n");
    let content = content.replace("\r\n", "\n").replace('\r', "\n");
    Ok((content, has_crlf, bom))
}

/// 偵測開頭的 BOM（UTF-8 / UTF-16 LE / UTF-16 BE），回傳 BOM 位元組；無則 None。
fn detect_bom(bytes: &[u8]) -> Option<Vec<u8>> {
    if bytes.len() >= 3 && bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
        return Some(bytes[..3].to_vec());
    }
    if bytes.len() >= 2 && bytes.starts_with(&[0xFF, 0xFE]) {
        return Some(bytes[..2].to_vec());
    }
    if bytes.len() >= 2 && bytes.starts_with(&[0xFE, 0xFF]) {
        return Some(bytes[..2].to_vec());
    }
    None
}

/// 將換行正規化為 \n（\r\n 與 \r 皆轉 \n），供內容與 old_string / new_string 共用。
fn normalize_line_endings(s: &str) -> String {
    s.replace("\r\n", "\n").replace('\r', "\n")
}

/// 將內容寫回檔案，保留原始換行風格（CRLF 檔案寫回 CRLF）與 BOM。
fn write_preserving(
    path: &Path,
    content: &str,
    has_crlf: bool,
    bom: Option<&[u8]>,
) -> anyhow::Result<()> {
    let out = if has_crlf {
        content.replace('\n', "\r\n")
    } else {
        content.to_string()
    };
    let mut out_bytes = Vec::new();
    if let Some(b) = bom {
        out_bytes.extend_from_slice(b);
    }
    out_bytes.extend_from_slice(out.as_bytes());
    fs::write(path, out_bytes)?;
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





