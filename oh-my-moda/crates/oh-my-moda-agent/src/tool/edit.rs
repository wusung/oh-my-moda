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

        // Check if file exists
        if !Path::new(path).exists() {
            return Err(anyhow::anyhow!("File does not exist: {}", path));
        }

        // Read the file content
        let content = fs::read_to_string(path)?;

        if old_string.is_empty() {
            return Err(anyhow::anyhow!("'old_string' must not be empty"));
        }

        // Count occurrences: 0 -> not found, >1 -> ambiguous (refuse to guess).
        let occurrences = content.matches(old_string).count();
        match occurrences {
            0 => Err(anyhow::anyhow!("String not found in file: {}", old_string)),
            1 => {
                let updated = content.replacen(old_string, new_string, 1);
                fs::write(path, updated)?;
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
#[cfg(test)]
mod tests {
    use super::*;

    fn write_tmp(name: &str, content: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "ommd-edit-tool-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join(name);
        std::fs::write(&path, content).unwrap();
        path
    }

    #[tokio::test]
    async fn replaces_unique_occurrence() {
        let path = write_tmp("unique.txt", "hello foo world");
        let tool = EditTool::new();
        let out = tool
            .invoke(json!({"path": path.to_str().unwrap(), "old_string": "foo", "new_string": "bar"}))
            .await
            .unwrap();
        assert_eq!(out["success"], true);
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "hello bar world");
    }

    #[tokio::test]
    async fn missing_old_string_is_error() {
        let path = write_tmp("missing.txt", "hello world");
        let tool = EditTool::new();
        let err = tool
            .invoke(json!({"path": path.to_str().unwrap(), "old_string": "nope-xyz", "new_string": "bar"}))
            .await
            .expect_err("missing old_string must error");
        assert!(err.to_string().contains("String not found"), "unexpected: {err}");
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "hello world");
    }

    #[tokio::test]
    async fn ambiguous_old_string_is_error() {
        let path = write_tmp("dup.txt", "foo and foo");
        let tool = EditTool::new();
        let err = tool
            .invoke(json!({"path": path.to_str().unwrap(), "old_string": "foo", "new_string": "bar"}))
            .await
            .expect_err("ambiguous old_string must error");
        assert!(err.to_string().contains("not unique"), "unexpected: {err}");
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "foo and foo");
    }

    #[tokio::test]
    async fn empty_old_string_is_error() {
        let path = write_tmp("empty.txt", "abc");
        let tool = EditTool::new();
        let err = tool
            .invoke(json!({"path": path.to_str().unwrap(), "old_string": "", "new_string": "x"}))
            .await
            .expect_err("empty old_string must error");
        assert!(err.to_string().contains("must not be empty"), "unexpected: {err}");
    }
}
