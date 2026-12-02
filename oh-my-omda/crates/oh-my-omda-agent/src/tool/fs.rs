use crate::tool::Tool;
use async_trait::async_trait;
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};

/// A simple file system tool that can read, write, and list files.
pub struct FsTool;

impl FsTool {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl Tool for FsTool {
    fn name(&self) -> &'static str {
        "fs"
    }

    fn description(&self) -> &'static str {
        "A tool for interacting with the file system. Supports read, write, and list operations."
    }

    async fn invoke(&self, args: Value) -> Result<Value, anyhow::Error> {
        // We expect the args to be an object with an "operation" field.
        let operation = args.get("operation")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow::anyhow!("Missing or invalid 'operation' in fs tool args"))?;

        match operation {
            "read" => {
                let path = args.get("path")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| anyhow::anyhow!("Missing or invalid 'path' for read operation"))?;
                let content = fs::read_to_string(path)?;
                Ok(json!({ "content": content }))
            }
            "write" => {
                let path = args.get("path")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| anyhow::anyhow!("Missing or invalid 'path' for write operation"))?;
                let content = args.get("content")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| anyhow::anyhow!("Missing or invalid 'content' for write operation"))?;
                fs::write(path, content)?;
                Ok(json!({ "success": true }))
            }
            "list" => {
                let path = args.get("path")
                    .and_then(|v| v.as_str())
                    .unwrap_or(".");
                let mut entries = Vec::new();
                for entry in fs::read_dir(path)? {
                    let entry = entry?;
                    let path = entry.path();
                    if let Some(file_name) = path.file_name().and_then(|s| s.to_str()) {
                        entries.push(file_name.to_string());
                    }
                }
                Ok(json!({ "entries": entries }))
            }
            _ => Err(anyhow::anyhow!("Unknown operation: {}", operation)),
        }
    }
}
