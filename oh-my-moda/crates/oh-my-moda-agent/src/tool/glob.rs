use crate::tool::{FileUse, HiddenPaths, Tool};
use async_trait::async_trait;
use serde_json::{json, Value};
use std::any::Any;
use std::path::Path;
use std::sync::Arc;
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
    fn name(&self) -> String {
        "glob".to_string()
    }

    fn description(&self) -> String {
        "Find files matching a glob pattern. Prefer over bash find/glob for filename searching. There is no path parameter; put the directory in the pattern.".to_string()
    }

    /// 唯讀工具，Manual 模式免逐次權限詢問（D-095，對標 Claude Code Glob）。
    fn requires_permission(&self) -> bool {
        false
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "pattern": {
                    "type": "string",
                    "description": "The glob pattern to match files against"
                }
            },
            "required": ["pattern"]
        })
    }

    fn file_use(&self, args: &Value) -> FileUse {
        if args.get("pattern").and_then(|v| v.as_str()).is_none_or(str::is_empty) { FileUse::None } else { FileUse::Glob { key: "pattern" } }
    }

    async fn invoke(&self, args: Value) -> anyhow::Result<Value> {
        self.invoke_filtered(args, &Arc::new(HiddenPaths::default())).await
    }

    async fn invoke_filtered(&self, args: Value, hidden: &Arc<HiddenPaths>) -> anyhow::Result<Value> {
        let pattern = args
            .get("pattern")
            .and_then(|v| v.as_str())
            .map(|v| v.to_string())
            .ok_or_else(|| anyhow::anyhow!("Missing or invalid 'pattern' argument"))?;

        // sort / limit 不是 Glob 的參數（與 Claude Code 對齊）；傳入回 InputValidationError（FR-250-05-02/03）。
        for key in ["sort", "limit"] {
            if args.get(key).is_some() {
                return Err(anyhow::anyhow!(
                    "Glob failed due to the following issue:\nAn unexpected parameter `{key}` was provided"
                ));
            }
        }

        let hidden = Arc::clone(hidden);
        super::blocking::run(move |cancelled| {
            if cancelled.is_cancelled() {
                return Err(anyhow::anyhow!("glob was cancelled"));
            }
            let mut files = Vec::new();
            for entry in glob(&pattern)? {
                if cancelled.is_cancelled() {
                    break;
                }
                let Some(path) = entry.ok() else { continue };
                if !hidden.hides(&path) && super::read_fence::allows(&path) {
                    if let Some(path_str) = path.to_str() {
                        files.push(path_str.to_string());
                    }
                }
            }

            Ok(json!({ "files": files }))
        }).await
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}