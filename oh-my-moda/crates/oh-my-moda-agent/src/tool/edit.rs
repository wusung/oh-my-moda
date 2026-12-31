use crate::tool::{AccessKind, FileUse, Tool};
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
    fn name(&self) -> String {
        "edit".to_string()
    }

    fn description(&self) -> String {
        "Replace a specific string in a file with another string. Prefer over bash sed for precise text replacement. old_string must be unique; otherwise provide more context or set replace_all to true. old_string must be copied verbatim, including indentation, without line numbers. Read the file before you edit it.".to_string()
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
                },
                "replace_all": {
                    "type": "boolean",
                    "description": "Replace all occurrences of old_string (default false)"
                }
            },
            "required": ["path", "old_string", "new_string"]
        })
    }

    fn file_use(&self, args: &Value) -> FileUse {
        FileUse::path(AccessKind::Write, "path", args)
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

        let path = Path::new(path);
        let replace_all = replace_all(&args)?;
        let plan = plan(path, old_string, new_string, replace_all, |path| fs::read(path))?;
        let mut bytes = plan.bom.unwrap_or_default();
        bytes.extend_from_slice(plan.after.as_bytes());
        fs::write(path, bytes)?;
        Ok(json!({
            "success": true,
            "lines_added": count_lines(new_string),
            "lines_removed": count_lines(old_string),
        }))
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// 一次替換的結果；兩份內容都不含 BOM。
pub(crate) struct EditPlan {
    /// 檔案開頭的 BOM，寫回時保留。
    pub bom: Option<Vec<u8>>,
    /// 檔案原本的內容，換行未經轉換。
    pub before: String,
    /// 要寫入的內容。檔案含 CRLF 時，所有換行都寫成 CRLF。
    pub after: String,
}

/// 解析 `replace_all` 引數：缺失或 `null` → false；布林照用；`"true"`/`"false"` 字串照字面；
/// 其他型別 → 錯誤。
pub(crate) fn replace_all(args: &Value) -> anyhow::Result<bool> {
    match args.get("replace_all") {
        None | Some(Value::Null) => Ok(false),
        Some(Value::Bool(b)) => Ok(*b),
        Some(Value::String(s)) => match s.as_str() {
            "true" => Ok(true),
            "false" => Ok(false),
            _ => Err(anyhow::anyhow!("Invalid 'replace_all' argument: must be true or false")),
        },
        _ => Err(anyhow::anyhow!("Invalid 'replace_all' argument: must be true or false")),
    }
}

/// 模型把 `replace_all` 寫成字串時換成布林值，之後的檢查與 hook 才會一致。
pub(crate) fn normalize(tool: &str, args: &mut Value) {
    if tool != "edit" || !args.get("replace_all").is_some_and(Value::is_string) {
        return;
    }
    if let Ok(value) = replace_all(args) {
        args["replace_all"] = Value::Bool(value);
    }
}

/// 讀取檔案並算出替換後的內容，不寫入。執行與核准提示共用，提示顯示的才會是實際寫入的內容；
/// `read` 是讀檔方式。
pub(crate) fn plan(
    path: &Path,
    old_string: &str,
    new_string: &str,
    replace_all: bool,
    read: impl FnOnce(&Path) -> std::io::Result<Vec<u8>>,
) -> anyhow::Result<EditPlan> {
    if !path.exists() {
        return Err(anyhow::anyhow!("File does not exist: {}", path.display()));
    }
    if old_string.is_empty() {
        return Err(anyhow::anyhow!("'old_string' must not be empty"));
    }
    // 兩字串在換行正規化後相同，在讀檔前即判斷（規則 4）。
    let old_string = normalize_line_endings(old_string);
    let new_string = normalize_line_endings(new_string);
    if old_string == new_string {
        return Err(anyhow::anyhow!("No changes to make: old_string and new_string are exactly the same."));
    }
    let bytes = read(path)?;
    let bom = detect_bom(&bytes);
    let before = String::from_utf8(strip_bom(&bytes))?;
    let content = normalize_line_endings(&before);

    // Count occurrences: 0 -> not found, 1 -> single replace, >1 -> replace all only when replace_all.
    match content.matches(&old_string).count() {
        0 => Err(anyhow::anyhow!("{}", locate::not_found(&content, &old_string))),
        n if n > 1 && !replace_all => Err(anyhow::anyhow!("{}", locate::not_unique(&content, &old_string))),
        _ => {
            let updated = if replace_all {
                content.replace(&old_string, &new_string)
            } else {
                content.replacen(&old_string, &new_string, 1)
            };
            let after = if before.contains("\r\n") { updated.replace('\n', "\r\n") } else { updated };
            Ok(EditPlan { bom, before, after })
        }
    }
}

/// 偵測開頭的 BOM（UTF-8 / UTF-16 LE / UTF-16 BE），回傳 BOM 位元組；無則 None。
fn detect_bom(bytes: &[u8]) -> Option<Vec<u8>> {
    if bytes.len() >= 3 && bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
        return Some(bytes[..3].to_vec());
    }
    if bytes.len() >= 2 && bytes.starts_with(&[0xFF, 0xFE]) {
        return Some(bytes[..2].to_vec());
    }
    if bytes.len() >= 2 && bytes.starts_with(&[0xFE, 0xFF]) {
        return Some(bytes[..2].to_vec());
    }
    None
}

/// 將換行正規化為 \n（\r\n 與 \r 皆轉 \n），供內容與 old_string / new_string 共用。
fn normalize_line_endings(s: &str) -> String {
    s.replace("\r\n", "\n").replace('\r', "\n")
}

/// 移除開頭的 BOM（UTF-8 / UTF-16 LE / UTF-16 BE），回傳去 BOM 後的位元組。
fn strip_bom(bytes: &[u8]) -> Vec<u8> {
    if bytes.len() >= 3 && bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
        return bytes[3..].to_vec();
    }
    if bytes.len() >= 2 && bytes.starts_with(&[0xFF, 0xFE]) {
        return bytes[2..].to_vec();
    }
    if bytes.len() >= 2 && bytes.starts_with(&[0xFE, 0xFF]) {
        return bytes[2..].to_vec();
    }
    bytes.to_vec()
}

/// 計算字串的行數：空字串為 0，否則以換行分隔（尾端換行不額外計一行）。
fn count_lines(s: &str) -> u64 {
    if s.is_empty() {
        0
    } else {
        s.lines().count() as u64
    }
}

mod locate;

#[cfg(test)]
mod tests;





