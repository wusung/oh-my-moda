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
            // Search in a single file（二進位／非 UTF-8 檔案略過，不得因一個壞檔讓整次 Grep 失敗）
            search_file(path_ref, &regex, path, &mut matches)?;
        } else if path_ref.is_dir() {
            // Search recursively in directory（個別檔案讀取失敗或非 UTF-8 時略過，繼續下一個檔）
            for entry in walkdir::WalkDir::new(path) {
                let entry = match entry {
                    Ok(e) => e,
                    Err(_) => continue,
                };
                let entry_path = entry.path();
                if entry_path.is_file() {
                    let path_label = entry_path.to_string_lossy();
                    let _ = search_file(entry_path, &regex, &path_label, &mut matches);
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

/// 讀取單一檔案並搜尋比對。非 UTF-8（二進位）檔案與不可讀檔案靜默略過，
/// 避免 `fs::read_to_string` 對無效 UTF-8 串流回傳
/// "stream did not contain valid UTF-8" 導致整次查詢失敗。
fn search_file(path: &Path, regex: &Regex, path_label: &str, matches: &mut Vec<String>) -> anyhow::Result<()> {
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(_) => return Ok(()),
    };
    let content = match std::str::from_utf8(&bytes) {
        Ok(s) => s,
        Err(_) => return Ok(()),
    };
    for (line_num, line) in content.lines().enumerate() {
        if regex.is_match(line) {
            matches.push(format!("{}:{}:{}", path_label, line_num + 1, line));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
