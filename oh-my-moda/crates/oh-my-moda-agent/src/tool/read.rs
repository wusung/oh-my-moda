use crate::tool::{AccessKind, FileUse, Tool};
use async_trait::async_trait;
use serde_json::{json, Value};
use std::any::Any;
use std::path::Path;
use super::{blocking, read_fence};

pub mod page;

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
        "Read the contents of a text file. Prefer over bash cat for file reading. \
         Each line is returned as its line number, a tab, then the line content. The line number and tab are not part of the file: \
         never include them in the edit tool's old_string or new_string. \
         By default the whole file is read; do that unless you already know which part you need, and then read that part in one call instead of several small ranges. \
         If it is too long, the first page is returned with a PARTIAL view notice that gives the offset and limit for the next page. \
         Files over 256 KB must be read with offset and limit. \
         Prefer absolute paths. Do not read a file again just to check an edit or write you made: those tools report an error when they fail."
            .to_string()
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
                },
                "offset": {
                    "type": "integer",
                    "minimum": 0,
                    "description": "The line number to start reading from (1-based, default 1)"
                },
                "limit": {
                    "type": "integer",
                    "minimum": 1,
                    "description": "The number of lines to read (default: to the end of the file)"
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

        let path_owned = Path::new(path).to_path_buf();
        blocking::run(move |cancelled| {
            if cancelled.is_cancelled() {
                return Err(anyhow::anyhow!("read was cancelled"));
            }
            // read_fence 的圍欄必須帶入阻塞執行緒：沒有範圍時一律放行，
            // 漏帶會把圍欄外的檔案列出來。
            if !read_fence::allows(&path_owned) {
                return Err(anyhow::anyhow!(
                    "permission denied: {} is outside the allowed directories",
                    path_owned.display()
                ));
            }

            // Check if file exists
            if !path_owned.exists() {
                return Err(anyhow::anyhow!("File does not exist: {}", path_owned.display()));
            }

            let range = page::Range {
                offset: integer_arg(&args, "offset", 0)?,
                limit: integer_arg(&args, "limit", 1)?,
            };
            let max_tokens = page::parse_max_tokens(std::env::var(page::MAX_TOKENS_ENV).ok().as_deref());
            let output = page::read_file(&path_owned, range, max_tokens)?;
            let mut result = json!({ "content": output.content });
            if let Some(notice) = output.notice {
                result["notice"] = json!(notice);
            }
            Ok(result)
        }).await
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

#[cfg(test)]
mod tests;

/// 選填的整數參數；未給或 null 為 `None`，小於 `min` 或不是整數就報錯。
fn integer_arg(args: &Value, name: &str, min: u64) -> anyhow::Result<Option<u64>> {
    match args.get(name) {
        None | Some(Value::Null) => Ok(None),
        Some(v) => v.as_u64().filter(|n| *n >= min).map(Some).ok_or_else(|| {
            anyhow::anyhow!("Invalid '{name}' argument: expected an integer of at least {min}, got {v}")
        }),
    }
}
