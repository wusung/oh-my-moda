//! 外掛附的 hook（D-201）：ommd 不執行，載入外掛時警告一次。
//!
//! Claude Code 的來源有兩處：`hooks/hooks.json`，以及 manifest 的 `hooks`（路徑、行內物件，或兩者的陣列）。

pub mod check;
pub mod load;

use super::layout;
use oh_my_moda_config::printable::is_unprintable;
use serde_json::Value;
use std::path::{Path, PathBuf};

const DEFAULT_FILE: &str = "hooks/hooks.json";

/// manifest 的 hook 路徑：須以 `./` 開頭，解析符號連結後仍在外掛目錄內（FR-311-24）。`root` 須已解析符號連結。
/// 失敗時只回傳原因（不含路徑）；整個外掛或該筆如何處理由呼叫端決定。
pub(super) fn manifest_file(root: &Path, path: &str) -> Result<PathBuf, &'static str> {
    if !path.starts_with("./") {
        return Err("路徑必須以 ./ 開頭");
    }
    let file = root.join(path).canonicalize().map_err(|_| "路徑不存在")?;
    if !file.starts_with(root) {
        return Err("路徑解析後在外掛目錄外");
    }
    Ok(file)
}

/// 外掛附有 hook 時的警告；不含 hook 內容。
pub(super) fn warning(root: &Path, name: &str) -> Option<String> {
    let count = count(root);
    let name: String = name.chars().filter(|c| !is_unprintable(*c)).collect();
    (count > 0).then(|| {
        format!("plugin \"{name}\": ommd does not run plugin hooks; its hooks will not run ({count} hook(s)).")
    })
}

pub(super) fn count(root: &Path) -> usize {
    let mut files = Vec::new();
    add_file(root, DEFAULT_FILE, &mut files);
    let mut total = 0;
    let declared = layout::manifests(root).find_map(|m| m.get("hooks").cloned());
    let entries = match declared {
        Some(Value::Array(entries)) => entries,
        other => other.into_iter().collect(),
    };
    for entry in &entries {
        match entry {
            Value::String(path) => add_file(root, path, &mut files),
            inline => total += handlers(inline),
        }
    }
    let read = |file: &PathBuf| serde_json::from_str::<Value>(&std::fs::read_to_string(file).ok()?).ok();
    total + files.iter().filter_map(read).map(|v| handlers(&v)).sum::<usize>()
}

/// 加入外掛內的檔案；不存在、離開外掛或已加入（預設檔又列在 manifest）時略過。
fn add_file(root: &Path, path: &str, files: &mut Vec<PathBuf>) {
    let (Ok(root), Ok(file)) = (root.canonicalize(), root.join(path).canonicalize()) else { return };
    if file.starts_with(root) && file.is_file() && !files.contains(&file) {
        files.push(file);
    }
}

/// 事件表中的 hook 數量；有沒有外層的 `"hooks"` 都接受。
fn handlers(value: &Value) -> usize {
    let events = value.get("hooks").unwrap_or(value).as_object();
    let groups = events.into_iter().flat_map(|m| m.values()).filter_map(Value::as_array).flatten();
    groups.filter_map(|group| group.get("hooks")?.as_array()).map(Vec::len).sum()
}

#[cfg(test)]
mod tests;
