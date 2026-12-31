use crate::tool::{AccessKind, FileUse, Tool};
use async_trait::async_trait;
use serde_json::{json, Value};
use std::any::Any;
use std::fs;
use std::path::Path;

/// A tool for creating or overwriting files.
pub struct WriteTool;

impl WriteTool {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl Tool for WriteTool {
    fn name(&self) -> String {
        "write".to_string()
    }

    fn description(&self) -> String {
        "Create or overwrite a file with the given content. Prefer over bash redirection/tee for file writing. Use it for new files or full replacement; use edit to change part of a file.".to_string()
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "path": {
                    "type": "string",
                    "description": "The file path to write to"
                },
                "content": {
                    "type": "string",
                    "description": "The content to write to the file"
                }
            },
            "required": ["path", "content"]
        })
    }

    fn file_use(&self, args: &Value) -> FileUse {
        FileUse::path(AccessKind::Write, "path", args)
    }

    async fn invoke(&self, args: Value) -> anyhow::Result<Value> {
        let path = args.get("path")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow::anyhow!("Missing or invalid 'path' argument"))?;
        let content = args.get("content")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow::anyhow!("Missing or invalid 'content' argument"))?;

        // Create parent directories if they don't exist
        if let Some(parent) = Path::new(path).parent() {
            if !parent.exists() {
                fs::create_dir_all(parent)?;
            }
        }

        let path = Path::new(path);
        // 既有檔案的內容被整份取代，其行數即為移除行數；檔案不存在則為 0。
        let lines_removed = fs::read_to_string(path)
            .map(|s| count_lines(&s))
            .unwrap_or(0);

        // Create parent directories if they don't exist
        if let Some(parent) = path.parent() {
            if !parent.exists() {
                fs::create_dir_all(parent)?;
            }
        }

        fs::write(path, content)?;
        Ok(json!({
            "success": true,
            "lines_added": count_lines(content),
            "lines_removed": lines_removed,
        }))
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// 計算字串的行數：空字串為 0，否則以換行分隔（尾端換行不額外計一行）。
fn count_lines(s: &str) -> u64 {
    if s.is_empty() {
        0
    } else {
        s.lines().count() as u64
    }
}

#[cfg(test)]
mod tests;