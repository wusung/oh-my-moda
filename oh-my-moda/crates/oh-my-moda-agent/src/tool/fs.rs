use crate::tool::{AccessKind, FileUse, HiddenPaths, Tool};
use async_trait::async_trait;
use serde_json::{json, Value};
use std::any::Any;
use std::fs;

/// A simple file system tool that can read, write, and list files.
pub struct FsTool;

impl FsTool {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl Tool for FsTool {
    fn name(&self) -> String {
        "fs".to_string()
    }

    fn description(&self) -> String {
        "A tool for interacting with the file system. Supports read, write, and list operations. Prefer over bash commands for file system operations.".to_string()
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "operation": {
                    "type": "string",
                    "enum": ["read", "write", "list"],
                    "description": "The operation to perform"
                },
                "path": {
                    "type": "string",
                    "description": "The file path to operate on"
                },
                "content": {
                    "type": "string",
                    "description": "The content to write (required for write operation)"
                }
            },
            "required": ["operation"],
            "dependencies": {
                "write": ["path", "content"],
                "read": ["path"]
            }
        })
    }

    fn file_use(&self, args: &Value) -> FileUse {
        match args.get("operation").and_then(|v| v.as_str()) {
            Some("read") => FileUse::path(AccessKind::Read, "path", args),
            Some("write") => FileUse::path(AccessKind::Write, "path", args),
            Some("list") if args.get("path").and_then(|v| v.as_str()) != Some("") => FileUse::Path { kind: AccessKind::List, key: "path" },
            _ => FileUse::None,
        }
    }

    async fn invoke(&self, args: Value) -> anyhow::Result<Value> {
        self.invoke_filtered(args, &HiddenPaths::default()).await
    }

    async fn invoke_filtered(&self, args: Value, hidden: &HiddenPaths) -> anyhow::Result<Value> {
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
                    if hidden.hides(&path) { continue; }
                    if let Some(file_name) = path.file_name().and_then(|s| s.to_str()) {
                        entries.push(file_name.to_string());
                    }
                }
                Ok(json!({ "entries": entries }))
            }
            _ => Err(anyhow::anyhow!("Unknown operation: {}", operation)),
        }
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
