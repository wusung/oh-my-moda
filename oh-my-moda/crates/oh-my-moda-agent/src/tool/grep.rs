use crate::tool::{AccessKind, FileUse, HiddenPaths, Tool};
use async_trait::async_trait;
use regex::Regex;
use regex::RegexBuilder;
use serde_json::{json, Value};
use std::fs;
use std::path::Path;
use std::any::Any;

/// Grep 預設最多回傳的比對筆數（0＝不限），照 REQ-250 §5.5.1 與 Claude Code 對齊。
const DEFAULT_HEAD_LIMIT: u64 = 250;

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
    fn name(&self) -> String {
        "grep".to_string()
    }

    fn description(&self) -> String {
        "Search for content matching a regular expression in files. Prefer over bash grep for content searching. path is required.".to_string()
    }

    /// 唯讀工具，Manual 模式免逐次權限詢問（D-095，對標 Claude Code Grep）。
    fn requires_permission(&self) -> bool {
        false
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
                },
                "head_limit": {
                    "type": "number",
                    "description": "Maximum number of matches to return. Default 250. 0 means no limit."
                },
                "case_insensitive": {
                    "type": "boolean",
                    "description": "Case-insensitive matching (-i). Default false."
                }
            },
            "required": ["pattern", "path"]
        })
    }

    fn file_use(&self, args: &Value) -> FileUse {
        FileUse::path(AccessKind::Search, "path", args)
    }

    async fn invoke(&self, args: Value) -> anyhow::Result<Value> {
        self.invoke_filtered(args, &HiddenPaths::default()).await
    }

    async fn invoke_filtered(&self, args: Value, hidden: &HiddenPaths) -> anyhow::Result<Value> {
        let pattern = args.get("pattern")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow::anyhow!("Missing or invalid 'pattern' argument"))?;
        let path = args.get("path")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow::anyhow!("Missing or invalid 'path' argument"))?;

        let head_limit = args.get("head_limit")
            .and_then(|v| v.as_u64())
            .unwrap_or(DEFAULT_HEAD_LIMIT);
        let case_insensitive = args.get("case_insensitive")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);

        // Compile the regex（literal `{` / `}` 已轉義，避免 unclosed counted repetition）
        let mut builder = RegexBuilder::new(&escape_literal_braces(pattern));
        if case_insensitive {
            builder.case_insensitive(true);
        }
        let regex = builder.build()?;

        // Check if path is a file or directory
        let path_ref = Path::new(path);
        let mut out = GrepOutput::default();
        let mut truncated = false;

        if path_ref.is_file() {
            // 明確指定的單一檔：讀不到就回錯（同 ripgrep）；二進位檔略過並附提示
            let bytes = fs::read(path_ref)
                .map_err(|e| anyhow::anyhow!("{}: {}", path, e))?;
            if let Some(offset) = nul_offset(&bytes) {
                out.notes.push(format!(
                    "{}: binary file skipped (found \"\\0\" byte around offset {})",
                    path, offset
                ));
            } else {
                truncated = search_bytes(&bytes, &regex, path, &mut out.matches, head_limit);
            }
        } else if path_ref.is_dir() {
            // 遞迴搜尋：二進位檔略過（同 ripgrep）；個別檔讀取失敗記入 errors，不讓整次查詢失敗
            for entry in walkdir::WalkDir::new(path).into_iter().filter_entry(|e| !hidden.hides(e.path())) {
                let entry = match entry {
                    Ok(e) => e,
                    Err(e) => {
                        out.errors.push(e.to_string());
                        continue;
                    }
                };
                let entry_path = entry.path();
                if !entry_path.is_file() || (entry.path_is_symlink() && !crate::tool::read_fence::allows(entry_path)) {
                    continue;
                }
                let path_label = entry_path.to_string_lossy();
                match fs::read(entry_path) {
                    Ok(bytes) if nul_offset(&bytes).is_none() => {
                        truncated = search_bytes(&bytes, &regex, &path_label, &mut out.matches, head_limit) || truncated;
                    }
                    Ok(_) => {}
                    Err(e) => out.errors.push(format!("{}: {}", path_label, e)),
                }
                if truncated {
                    break;
                }
            }
        } else {
            return Err(anyhow::anyhow!("Path does not exist: {}", path));
        }

        if truncated {
            out.notes.push(format!(
                "[Showing results with pagination = limit: {}]",
                head_limit
            ));
        }

        Ok(out.into_json())
    }

    fn as_any(&self) -> &(dyn Any + 'static) {
        self
    }
}

#[derive(Default)]
struct GrepOutput {
    matches: Vec<String>,
    errors: Vec<String>,
    notes: Vec<String>,
}

impl GrepOutput {
    /// `matches` 一律輸出；`errors`／`notes` 只在非空時輸出。
    fn into_json(self) -> Value {
        let mut obj = json!({ "matches": self.matches });
        if !self.errors.is_empty() {
            obj["errors"] = json!(self.errors);
        }
        if !self.notes.is_empty() {
            obj["notes"] = json!(self.notes);
        }
        obj
    }
}

/// 二進位判定（對齊 ripgrep）：含 NUL 位元組即視為二進位檔，回傳第一個 NUL 的位移。
fn nul_offset(bytes: &[u8]) -> Option<usize> {
    bytes.iter().position(|&b| b == 0)
}

/// 以 lossy 解碼比對文字內容：非 UTF-8 位元組（例 Latin-1）換成 U+FFFD 後照常比對，
/// 不再因 "stream did not contain valid UTF-8" 失敗或整檔略過。
/// 傳回 true 表示已達到 head_limit 並截斷。
fn search_bytes(bytes: &[u8], regex: &Regex, path_label: &str, matches: &mut Vec<String>, head_limit: u64) -> bool {
    let content = String::from_utf8_lossy(bytes);
    for (line_num, line) in content.lines().enumerate() {
        if head_limit > 0 && matches.len() >= head_limit as usize {
            return true;
        }
        if regex.is_match(line) {
            matches.push(format!("{}:{}:{}", path_label, line_num + 1, line));
        }
    }
    false
}

#[cfg(test)]
mod tests;
