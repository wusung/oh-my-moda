use crate::tool::Tool;
use async_trait::async_trait;
use regex::Regex;
use serde_json::{json, Value};
use std::fs;
use std::path::Path;
use std::any::Any;

/// 將 pattern 中「非合法計數重複」的 `{` / `}` 轉義為 literal，使
/// `Ultrareview {...}` 這類含大括號的 pattern 不再觸發
/// `unclosed counted repetition`；合法的 `{n}`、`{n,}`、`{n,m}` 保持不變，
/// 不改變對外 regex 行為。
fn escape_literal_braces(pattern: &str) -> String {
    let chars: Vec<char> = pattern.chars().collect();
    let mut out = String::with_capacity(chars.len());
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '{' {
            // 嘗試解析合法的計數重複：{n}、{n,}、{n,m}
            let mut j = i + 1;
            let mut num = String::new();
            while j < chars.len() && chars[j].is_ascii_digit() {
                num.push(chars[j]);
                j += 1;
            }
            let mut valid_end: Option<usize> = None;
            if !num.is_empty() {
                if j < chars.len() && chars[j] == '}' {
                    valid_end = Some(j); // {n}
                } else if j < chars.len() && chars[j] == ',' {
                    j += 1;
                    let mut num2 = String::new();
                    while j < chars.len() && chars[j].is_ascii_digit() {
                        num2.push(chars[j]);
                        j += 1;
                    }
                    if j < chars.len() && chars[j] == '}' {
                        valid_end = Some(j); // {n,} 或 {n,m}
                    }
                }
            }
            if let Some(end) = valid_end {
                for k in i..=end {
                    out.push(chars[k]);
                }
                i = end + 1;
            } else {
                out.push('\\');
                out.push('{');
                i += 1;
            }
        } else if chars[i] == '}' {
            out.push('\\');
            out.push('}');
            i += 1;
        } else {
            out.push(chars[i]);
            i += 1;
        }
    }
    out
}

/// A tool for searching for content matching a regular expression in files.
pub struct GrepTool;

impl GrepTool {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl Tool for GrepTool {
    fn name(&self) -> &'static str {
        "grep"
    }

    fn description(&self) -> &'static str {
        "Search for content matching a regular expression in files. Prefer over bash grep for content searching."
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "pattern": {
                    "type": "string",
                    "description": "The regular expression pattern to search for"
                },
                "path": {
                    "type": "string",
                    "description": "The file or directory path to search in"
                }
            },
            "required": ["pattern", "path"]
        })
    }

    async fn invoke(&self, args: Value) -> Result<Value, anyhow::Error> {
        let pattern = args.get("pattern")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow::anyhow!("Missing or invalid 'pattern' argument"))?;
        let path = args.get("path")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow::anyhow!("Missing or invalid 'path' argument"))?;

        // Compile the regex（literal `{` / `}` 已轉義，避免 unclosed counted repetition）
        let regex = Regex::new(&escape_literal_braces(pattern))?;

        // Check if path is a file or directory
        let path_ref = Path::new(path);
        let mut matches = Vec::new();

        if path_ref.is_file() {
            // Search in a single file
            let content = fs::read_to_string(path)?;
            for (line_num, line) in content.lines().enumerate() {
                if regex.is_match(line) {
                    matches.push(format!("{}:{}:{}", path, line_num + 1, line));
                }
            }
        } else if path_ref.is_dir() {
            // Search recursively in directory
            for entry in walkdir::WalkDir::new(path) {
                let entry = entry?;
                let path = entry.path();
                if path.is_file() {
                    let content = fs::read_to_string(path)?;
                    for (line_num, line) in content.lines().enumerate() {
                        if regex.is_match(line) {
                            let path_str = path.to_string_lossy();
                            matches.push(format!("{}:{}:{}", path_str, line_num + 1, line));
                        }
                    }
                }
            }
        } else {
            return Err(anyhow::anyhow!("Path does not exist: {}", path));
        }

        Ok(json!({ "matches": matches }))
    }

    fn as_any(&self) -> &(dyn Any + 'static) {
        self
    }
}

#[cfg(test)]
mod tests;