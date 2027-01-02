use crate::tool::{AccessKind, FileUse, HiddenPaths, Tool};
use async_trait::async_trait;
use serde_json::{json, Value};
use std::any::Any;
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::SystemTime;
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
        "Find files matching a glob pattern. Prefer over bash find/glob for filename searching. `path` is the directory to search in; defaults to the current working directory.".to_string()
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
                },
                "path": {
                    "type": "string",
                    "description": "The directory to search in. If not specified, the current working directory will be used."
                }
            },
            "required": ["pattern"],
            "additionalProperties": false
        })
    }

    fn file_use(&self, args: &Value) -> FileUse {
        if args.get("pattern").and_then(|v| v.as_str()).is_none_or(str::is_empty) {
            return FileUse::None;
        }
        // `path` 參數存在時，以它作為權限判定與搜尋根目錄；否則以 pattern 的固定目錄。
        // 這樣 deny 規則與 blockReads 才會同時檢查 `path`，避免繞過（D-392 / AC-250-05-01）。
        let has_path = args.get("path").and_then(|v| v.as_str()).is_some_and(|p| !p.is_empty());
        if has_path {
            FileUse::Path { kind: AccessKind::Search, key: "path" }
        } else {
            FileUse::Glob { key: "pattern" }
        }
    }

    async fn invoke(&self, args: Value) -> anyhow::Result<Value> {
        self.invoke_filtered(args, &Arc::new(HiddenPaths::default())).await
    }

    async fn invoke_filtered(&self, args: Value, hidden: &Arc<HiddenPaths>) -> anyhow::Result<Value> {
        let pattern = args
            .get("pattern")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow::anyhow!("Missing or invalid 'pattern' argument"))?
            .to_string();

        // sort / limit 不是 Glob 的參數（與 Claude Code 對齊）；傳入回 InputValidationError（FR-250-05-02/03）。
        for key in ["sort", "limit"] {
            if args.get(key).is_some() {
                return Err(anyhow::anyhow!(
                    "Glob failed due to the following issue:\nAn unexpected parameter `{key}` was provided"
                ));
            }
        }

        let has_path = args.get("path").and_then(|v| v.as_str()).is_some_and(|p| !p.is_empty());
        let path_arg = args.get("path").and_then(|v| v.as_str()).map(|p| p.to_string());
        let hidden = Arc::clone(hidden);

        // D-394：不含 `/` 的樣式在沒有 `path` 時前綴 `**/`，使 `*.txt` 等同 `**/*.txt`
        // 在任何深度比對檔名，對標 Claude Code（REQ-250 FR-250-05-05、AC-250-05-04）。
        // 有 `path` 時以 path 為搜尋根目錄，樣式不加前綴（與 D-392 分開）。
        let pattern = if !has_path && !pattern.contains('/') {
            format!("**/{pattern}")
        } else {
            pattern.to_string()
        };

        super::blocking::run(move |cancelled| {
            if cancelled.is_cancelled() {
                return Err(anyhow::anyhow!("glob was cancelled"));
            }
            let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
            let cwd_str = cwd.to_string_lossy();
            let prefix = format!("{cwd_str}/");

            // 等效於使用者寫入的樣式。`target` 會把 glob 改寫成 `<cwd>/<固定目錄>/<尾>`
            // 的絕對路徑；這裡把 cwd 前綴剝掉，還原使用者意圖（FR-250-05-05、D-394）。
            let (root, use_abs_search, eff_pattern) = if has_path {
                let p = PathBuf::from(path_arg.as_deref().unwrap());
                let root = if p.is_absolute() { p } else { cwd.join(p) };
                (root, true, pattern.clone())
            } else if pattern.starts_with(&prefix) {
                (cwd.clone(), true, pattern[prefix.len()..].to_string())
            } else {
                (cwd.clone(), false, pattern.clone())
            };

            // 不含 `/` 的樣式只比對當前目錄（與 main 上既有行為一致；遞迴搜尋需明確寫 `**/*.txt`，D-394）。
            // 含目錄部分的樣式只比該層（FR-250-05-05，D-394）。
            let search_pattern = if eff_pattern.contains('/') {
                eff_pattern
            } else {
                eff_pattern.to_string()
            };
            let search = if use_abs_search {
                root.join(search_pattern)
            } else {
                PathBuf::from(search_pattern)
            };

            let Some(search_str) = search.to_str() else {
                return Ok(json!({ "files": [] }));
            };

            let mut files: Vec<PathBuf> = Vec::new();
            for entry in glob(search_str)? {
                if cancelled.is_cancelled() {
                    break;
                }
                let Ok(path) = entry else { continue };
                // 略過被 deny `Read(路徑)` 與 working-directory 圍欄擋住的檔案（FR-172-22、D-392）。
                if !hidden.hides(&path) && super::read_fence::allows(&path) {
                    files.push(path);
                }
            }

            let (out, notes) = Self::ranked_files(files);
            let mut obj = json!({ "files": out });
            if !notes.is_empty() {
                obj["notes"] = json!(notes);
            }
            Ok(obj)
        }).await
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// GlobTool 的固有方法（不屬於 `Tool` trait）。
impl GlobTool {
    /// 依修改時間排序（舊的在前；無法取得修改時間的排在後面），並取最多 100 筆。
    /// 超過 100 筆時回傳「Showing 100 of N」提示（FR-250-05-02/03）。
    fn ranked_files(mut files: Vec<PathBuf>) -> (Vec<String>, Vec<String>) {
        let mut timed: Vec<(Option<SystemTime>, PathBuf)> = files
            .into_iter()
            .map(|p| (fs::metadata(&p).and_then(|m| m.modified()).ok(), p))
            .collect();
        timed.sort_by(|a, b| match (&a.0, &b.0) {
            (Some(x), Some(y)) => x.cmp(y),
            (None, None) => std::cmp::Ordering::Equal,
            (None, Some(_)) => std::cmp::Ordering::Greater,
            (Some(_), None) => std::cmp::Ordering::Less,
        });

        let total = timed.len();
        let mut out: Vec<String> = Vec::new();
        let mut notes: Vec<String> = Vec::new();
        let take = total.min(100);
        for (_, p) in timed.iter().take(take) {
            if let Some(s) = p.to_str() {
                out.push(s.to_string());
            }
        }
        if total > 100 {
            notes.push(format!(
                "(Showing 100 of {total} matching files; Narrow the pattern or path to see the rest.)"
            ));
        }
        (out, notes)
    }
}

#[cfg(test)]
mod tests;
