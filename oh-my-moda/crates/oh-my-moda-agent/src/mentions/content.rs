//! SA-329（REQ-301 FR-301-03～05）：把一個引用變成要附上的文字。
//! 讀取權限由呼叫端先判斷；這裡只用 `visible` 排除目錄清單中不可見的項目。

use super::{Lines, Mention};
use crate::tool::read::page::{Range, read_file};
use serde_json::json;
use std::fs::{self, DirEntry};
use std::path::Path;

/// 目錄最多列出的項目數。
const MAX_ENTRIES: usize = 1000;
const NEWLINE: char = 10u8 as char;
const NUL: char = 0u8 as char;

/// 失敗時回傳不附的原因；訊息仍應照常送出。
pub fn attach(mention: &Mention, max_tokens: u64, visible: &dyn Fn(&Path) -> bool) -> Result<String, String> {
    let path = &mention.path;
    let kind = fs::metadata(path).map_err(|e| e.to_string())?;
    if kind.is_dir() {
        return list(path, visible);
    }
    // FIFO 與裝置檔開啟後可能卡住，不讀取。
    if !kind.is_file() {
        return Err("not a regular file".to_string());
    }
    file(path, mention.lines, max_tokens)
}

/// 格式與 Read 工具的結果相同；放不進上限時整個不附。
fn file(path: &Path, lines: Option<Lines>, max_tokens: u64) -> Result<String, String> {
    let mut input = json!({"path": path.display().to_string()});
    let mut range = Range::default();
    if let Some(Lines { first, last }) = lines {
        let (offset, limit) = (first as u64, (last - first) as u64 + 1);
        input["offset"] = json!(offset);
        input["limit"] = json!(limit);
        range = Range { offset: Some(offset), limit: Some(limit) };
    }
    let output = read_file(path, range, max_tokens).map_err(|e| format!("{e:#}"))?;
    if output.notice.is_some() {
        return Err(format!("the file exceeds {max_tokens} tokens"));
    }
    if output.content.contains(NUL) {
        return Err("binary file".to_string());
    }
    let call = format!("Called the read tool with the following input: {input}");
    Ok(format!("{call}{NEWLINE}{NEWLINE}Result of calling the read tool:{NEWLINE}{}", output.content))
}

/// 只列這一層的名稱，依名稱排序；目錄名稱後面加 `/`。
fn list(dir: &Path, visible: &dyn Fn(&Path) -> bool) -> Result<String, String> {
    let entries = fs::read_dir(dir).map_err(|e| e.to_string())?;
    let mut names: Vec<String> = entries.flatten().filter(|entry| visible(&entry.path())).map(|entry| name(&entry)).collect();
    names.sort_unstable();
    let total = names.len();
    names.truncate(MAX_ENTRIES);
    let count = match names.len() {
        shown if shown < total => format!("first {shown} of {total} entries"),
        _ => format!("{total} entries"),
    };
    let shown = one_line(&dir.display().to_string());
    names.insert(0, format!("Directory listing of {shown} ({count}):"));
    Ok(names.join(&NEWLINE.to_string()))
}

fn name(entry: &DirEntry) -> String {
    let mut name = one_line(&entry.file_name().to_string_lossy());
    if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
        name.push('/');
    }
    name
}

/// 檔名可以含換行，換掉後才不會被看成另一個項目。
fn one_line(name: &str) -> String {
    name.replace(char::is_control, "?")
}

#[cfg(test)]
mod tests;
