//! D-148／REQ-298：工具宣告自己存取哪個路徑，權限判定端正規化一次，工具再以同一個路徑執行。
//!
//! 新增會碰檔案的工具時，在工具內覆寫 `Tool::file_use`；漏掉的由 `file_access/tests.rs` 擋下。
//! 結果含多個檔案的工具（搜尋、列出）另要覆寫 `Tool::invoke_filtered`，在開檔之前略過被擋的檔案。

use super::Tool;
use oh_my_moda_config::path_rules::normalize::absolute;
use oh_my_moda_config::path_rules::{AccessKind, FileAccess, HiddenPaths};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

/// 工具對一次呼叫的宣告。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileUse {
    /// 沒有宣告（預設）；帶路徑參數的內建工具不得停在這裡。
    Undeclared,
    /// 這次呼叫不經由路徑規則管轄的檔案，或參數不完整（工具自己會回錯誤）。
    None,
    /// 存取參數 `key` 指定的路徑。
    Path { kind: AccessKind, key: &'static str },
    /// 參數 `key` 是 glob；目標為開頭不含萬用字元的目錄。
    Glob { key: &'static str },
}

impl FileUse {
    /// `args[key]` 是非空字串時宣告為 `kind`，否則交給工具回報參數錯誤。
    pub fn path(kind: AccessKind, key: &'static str, args: &Value) -> Self {
        if text(args, key).is_empty() { Self::None } else { Self::Path { kind, key } }
    }
}

fn text<'a>(args: &'a Value, key: &str) -> &'a str {
    args.get(key).and_then(Value::as_str).unwrap_or_default()
}

/// 正規化後的一次檔案存取；判定與執行共用。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileTarget {
    kind: AccessKind,
    key: &'static str,
    /// 模型寫的完整參數，用於舊規則比對與顯示。
    raw: String,
    /// `raw` 中代表 `path` 的部分（glob 為開頭的固定目錄，可能是空字串）。
    shown: String,
    /// 正規化後的絕對路徑。
    path: PathBuf,
    /// glob 中第一個萬用字元所在的那一層起的部分；空字串表示固定路徑但只要目錄（結尾是 `/`）。
    tail: Option<String>,
    is_glob: bool,
}

impl FileTarget {
    pub fn resolve(tool: &dyn Tool, args: &Value, cwd: &Path, home: Option<&Path>) -> Option<Self> {
        let (kind, key, glob) = match tool.file_use(args) {
            FileUse::Undeclared | FileUse::None => return None,
            FileUse::Path { kind, key } => (kind, key, false),
            FileUse::Glob { key } => (AccessKind::Search, key, true),
        };
        let raw = args.get(key).and_then(Value::as_str)?.to_string();
        let (shown, tail) = if glob { split_glob(&raw) } else { (raw.clone(), None) };
        let path = absolute(&shown, cwd, home);
        Some(Self { kind, key, raw, shown, path, tail, is_glob: glob })
    }

    pub fn access(&self) -> FileAccess<'_> {
        FileAccess { kind: self.kind, raw: &self.raw, path: &self.path }
    }

    pub fn raw(&self) -> &str {
        &self.raw
    }

    fn with_path(&self, args: &Value, path: String) -> Value {
        let mut args = args.clone();
        args[self.key] = json!(match &self.tail {
            Some(tail) => format!("{}/{tail}", path.trim_end_matches('/')),
            None => path,
        });
        args
    }

    /// 工具要開啟的絕對路徑；工作目錄不是 UTF-8 時無法寫進參數，回 `None`（沿用原參數，指向同一個檔）。
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// 工具要開啟的絕對路徑；工作目錄不是 UTF-8 時無法寫進參數，回 `None`（沿用原參數，指向同一個檔）。
    fn opened(&self) -> Option<&str> {
        self.path.to_str()
    }

    /// 路徑一律換成 [`Self::opened`] 的參數。
    pub fn opened_args(&self, args: &Value) -> Value {
        self.opened().map_or_else(|| args.clone(), |path| self.with_path(args, path.to_string()))
    }

    /// 給其他閘門（工作目錄圍欄、worktree、hook）的參數：字面與實際開啟的檔案可能不同時
    /// （`~/`、`..`），換成工具會開啟的絕對路徑；其餘保持模型寫的樣子。
    pub fn gate_args(&self, args: &Value) -> Value {
        let differs = self.shown == "~" || self.shown.starts_with("~/") || self.shown.split('/').any(|s| s == "..");
        match self.opened().filter(|_| differs) {
            Some(path) => self.with_path(args, path.to_string()),
            None => args.clone(),
        }
    }

    /// 以判定過的絕對路徑執行工具；輸出中的路徑還原成模型寫的樣子。
    pub async fn invoke(&self, tool: &dyn Tool, args: &Value, hidden: &HiddenPaths) -> anyhow::Result<Value> {
        let args = match self.opened() {
            Some(path) if self.is_glob => self.with_path(args, glob::Pattern::escape(path)),
            Some(path) => self.with_path(args, path.to_string()),
            None => args.clone(),
        };
        match tool.invoke_filtered(args, hidden).await {
            Ok(mut out) => {
                for key in ["matches", "files", "errors", "notes"] {
                    for item in out.get_mut(key).and_then(Value::as_array_mut).into_iter().flatten() {
                        if let Some(s) = item.as_str() {
                            *item = json!(self.relabel(s));
                        }
                    }
                }
                Ok(out)
            }
            Err(e) => Err(anyhow::anyhow!(self.relabel(&format!("{e:#}")))),
        }
    }

    /// 把第一個絕對路徑換回模型寫的路徑。
    fn relabel(&self, line: &str) -> String {
        let path = self.path.display().to_string();
        let Some((before, after)) = line.split_once(path.trim_end_matches('/')) else { return line.to_string() };
        // 比對結果以路徑開頭；路徑不在開頭且不是錯誤訊息時，那是檔案內容，不可改。
        if self.shown == path || !(before.is_empty() || before.ends_with(' ')) {
            return line.to_string();
        }
        let rest = after.strip_prefix('/').filter(|_| self.shown.is_empty() || self.shown.ends_with('/')).unwrap_or(after);
        format!("{before}{}{rest}", self.shown)
    }
}

/// 拆成（開頭不含萬用字元的路徑, 其餘）；沒有萬用字元時整個是目標。
/// 開頭的 `./` 拿掉、固定路徑的結尾 `/` 移到其餘部分，與 `glob` crate 的輸出一致。
fn split_glob(pattern: &str) -> (String, Option<String>) {
    let mut pattern = pattern;
    while let Some(rest) = pattern.strip_prefix("./") {
        pattern = rest;
    }
    let (fixed, tail) = match pattern.find(['*', '?', '[']) {
        Some(first) => pattern.split_at(pattern[..first].rfind('/').map_or(0, |i| i + 1)),
        None if pattern.ends_with('/') => (pattern, ""),
        None => return (pattern.to_string(), None),
    };
    let trimmed = fixed.trim_end_matches('/');
    let fixed = if trimmed.is_empty() && !fixed.is_empty() { "/" } else { trimmed };
    (fixed.to_string(), Some(tail.to_string()))
}

#[cfg(test)]
mod tests;
