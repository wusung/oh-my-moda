use crate::tool::Tool;
use async_trait::async_trait;
use serde_json::{json, Value};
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
    fn name(&self) -> &'static str {
        "read"
    }

    fn description(&self) -> &'static str {
        "Read the contents of a text file."
    }

    async fn invoke(&self, args: Value) -> Result<Value, anyhow::Error> {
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
}