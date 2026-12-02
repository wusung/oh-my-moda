use crate::tool::Tool;
use async_trait::async_trait;
use serde_json::{json, Value};
use glob::glob;

/// A tool for finding files based on patterns.
pub struct GlobTool;

impl GlobTool {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl Tool for GlobTool {
    fn name(&self) -> &'static str {
        "glob"
    }

    fn description(&self) -> &'static str {
        "Find files matching a glob pattern."
    }

    async fn invoke(&self, args: Value) -> Result<Value, anyhow::Error> {
        let pattern = args.get("pattern")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow::anyhow!("Missing or invalid 'pattern' argument"))?;

        let mut files = Vec::new();
        for entry in glob(pattern)? {
            if let Ok(path) = entry {
                if let Some(path_str) = path.to_str() {
                    files.push(path_str.to_string());
                }
            }
        }

        Ok(json!({ "files": files }))
    }
}