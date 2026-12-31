//! 工作目錄範圍判斷（D-066；SA-307 `auto`、D-067 讀取共用）。
//!
//! 工作目錄＝canonicalize(cwd) ∪ user/managed/custom `permissions.additionalDirectories`
//! （`block::working_directories`，project 層不匯入，FR-172-05）。
//! 目標路徑以 `resolve_path` 逐一元件展開符號連結（含懸空連結，D-134）；無法解析時不視為
//! 範圍內：write／edit 回 `UnresolvablePath`（acceptEdits 詢問，FR-153-32），讀取視為範圍外。

use std::path::{Path, PathBuf};

use super::resolve::resolve_path as resolve;
use super::{lexical_normalize, path_within, Decision, ToolClass};

/// 路徑是否位於工作目錄內（cwd＋`permissions.additionalDirectories`）。
pub fn within_working_directories(path: &Path, cwd: &Path) -> bool {
    within_dirs(path, cwd, &crate::block::working_directories(cwd))
}

/// 路徑是否位於可以寫入的工作目錄內：不含沙箱不開放的附加目錄（D-237）。
pub fn within_writable_directories(path: &Path, cwd: &Path) -> bool {
    within_dirs(path, cwd, &crate::block::writable_directories(cwd))
}

/// 同上，但工作目錄集合由呼叫端提供（`dirs` 應為已 canonicalize 的絕對路徑）。
pub fn within_dirs(path: &Path, cwd: &Path, dirs: &[PathBuf]) -> bool {
    match resolve(path, cwd) {
        Some(resolved) => dirs.iter().any(|d| path_within(&resolved, d)),
        None => false,
    }
}

/// write／edit 的分類：工具參數 `path`（相容 `file_path`）在工作目錄外時回
/// `FileEditOutsideWorkingDirs`，無法解析時回 `UnresolvablePath`，其餘（含未帶路徑）回 `FileEdit`。
pub fn classify_file_edit(tool_name: &str, args: &serde_json::Value, cwd: &Path) -> ToolClass {
    let key = if tool_name == "NotebookEdit" { "notebook_path" } else { "path" };
    let raw = match key {
        "notebook_path" => args.get("notebook_path").and_then(serde_json::Value::as_str),
        _ => args
            .get("path")
            .or_else(|| args.get("file_path"))
            .and_then(serde_json::Value::as_str),
    };
    let Some(p) = raw else { return ToolClass::FileEdit };
    match resolve(Path::new(p), cwd) {
        None => ToolClass::UnresolvablePath(cwd.join(p)),
        Some(r) if crate::block::writable_directories(cwd).iter().any(|d| path_within(&r, d)) => ToolClass::FileEdit,
        Some(r) => ToolClass::FileEditOutsideWorkingDirs(r),
    }
}

/// read／glob／grep 的分類（D-067）：目標（glob 取 `pattern`，其餘取 `path`）在工作目錄外時回
/// `ReadOnlyOutsideWorkingDirs`，其餘（含未帶路徑）回 `ReadOnly`。
pub fn classify_read(tool_name: &str, args: &serde_json::Value, cwd: &Path) -> ToolClass {
    let key = if tool_name == "glob" { "pattern" } else { "path" };
    match args.get(key).and_then(serde_json::Value::as_str) {
        Some(p) if !within_working_directories(Path::new(p), cwd) => {
            let shown = resolve(Path::new(p), cwd).unwrap_or_else(|| lexical_normalize(&cwd.join(p)));
            ToolClass::ReadOnlyOutsideWorkingDirs(shown)
        }
        _ => ToolClass::ReadOnly,
    }
}

/// acceptEdits（含 `Accept` 別名）在未命中規則時的模式矩陣。
pub fn accept_edits_decision(class: ToolClass) -> Decision {
    match class {
        ToolClass::ReadOnly | ToolClass::ReadOnlyCommand | ToolClass::FileEdit | ToolClass::FsCommandInCwd => Decision::Allow,
        ToolClass::ReadOnlyOutsideWorkingDirs(path) => Decision::Prompt {
            reason: format!(
                "ommd requested permissions to read from {}, but you haven't granted it yet.",
                path.display()
            ),
        },
        ToolClass::FileEditOutsideWorkingDirs(path) => Decision::Prompt {
            reason: format!(
                "ommd requested permissions to write to {}, but you haven't granted it yet.",
                path.display()
            ),
        },
        // 無法解析：回到一般詢問流程（FR-153-32、FR-304-02），不直接拒絕
        ToolClass::UnresolvablePath(path) => Decision::Prompt {
            reason: format!(
                "ommd requested permissions to write to {}, but the path cannot be resolved (symbolic link loop or unreadable component).",
                path.display()
            ),
        },
        // Guarded、AlwaysAsk 已由 `protected::decision` 處理，FsCommandOutside、LinkEscape 只用於 auto 模式，都不會走到這裡
        ToolClass::Other | ToolClass::FsCommandOutside | ToolClass::LinkEscape(_) | ToolClass::Guarded { .. } | ToolClass::AlwaysAsk(_) => Decision::Prompt {
            reason: "AcceptEdits mode only automatically allows read-only tools, file editing, and fs commands within working directory".to_string(),
        },
    }
}

#[cfg(test)]
mod tests;
