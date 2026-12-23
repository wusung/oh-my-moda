use crate::tool::{AccessKind, FileUse, Tool};
use async_trait::async_trait;
use serde_json::{json, Value};
use std::any::Any;
use std::fs;
use std::path::Path;

/// A tool for reading text files.
pub struct ReadTool;

impl ReadTool {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl Tool for ReadTool {
    fn name(&self) -> String {
        "read".to_string()
    }

    fn description(&self) -> String {
        "Read the contents of a text file. Prefer over bash cat for file reading.".to_string()
    }

    /// 唯讀工具，Manual 模式免逐次權限詢問（D-095，對標 Claude Code Read）。
    fn requires_permission(&self) -> bool {
        false
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "path": {
                    "type": "string",
                    "description": "The file path to read"
                }
            },
            "required": ["path"]
        })
    }

    fn file_use(&self, args: &Value) -> FileUse {
        FileUse::path(AccessKind::Read, "path", args)
    }

    async fn invoke(&self, args: Value) -> anyhow::Result<Value> {
        let path = args.get("path")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow::anyhow!("Missing or invalid 'path' argument"))?;

        // Check if file exists
        if !Path::new(path).exists() {
            return Err(anyhow::anyhow!("File does not exist: {}", path));
        }

        let content = fs::read_to_string(path)?;
        Ok(json!({ "content": content }))
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}