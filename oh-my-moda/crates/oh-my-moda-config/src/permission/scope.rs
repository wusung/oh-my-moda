//! 工作目錄範圍判斷（D-066 寫入；D-067 讀取；SA-307 `auto` 共用）。
//!
//! 工作目錄＝canonicalize(cwd) ∪ user/managed/custom `permissions.additionalDirectories`
//! （`block::working_directories`，project 層不匯入，FR-172-05）。
//! 目標路徑先相對 cwd 展開，再把「最長的既存前綴」canonicalize（解析 symlink），
//! 其餘不存在的元件以詞法正規化接上（處理 `..`）；無法 canonicalize 時視為範圍外
//! （fail-closed，呼叫端改走提示流程）。

use std::path::{Path, PathBuf};

use super::{lexical_normalize, path_within, Decision, ToolClass};

/// 路徑是否位於工作目錄內（cwd＋`permissions.additionalDirectories`）。
pub fn within_working_directories(path: &Path, cwd: &Path) -> bool {
    within_dirs(path, cwd, &crate::block::working_directories(cwd))
}

/// 同上，但工作目錄集合由呼叫端提供（`dirs` 應為已 canonicalize 的絕對路徑）。
pub fn within_dirs(path: &Path, cwd: &Path, dirs: &[PathBuf]) -> bool {
    match resolve(path, cwd) {
        Some(resolved) => dirs.iter().any(|d| path_within(&resolved, d)),
        None => false,
    }
}

/// 相對 cwd 展開後解析為正規化絕對路徑；最長既存前綴 canonicalize，其餘詞法接上。
pub fn resolve(path: &Path, cwd: &Path) -> Option<PathBuf> {
    let abs = if path.is_absolute() {
        path.to_path_buf()
    } else {
        cwd.join(path)
    };
    let existing = abs.ancestors().find(|a| a.exists())?;
    let canon = existing.canonicalize().ok()?;
    let rest = abs.strip_prefix(existing).ok()?;
    Some(lexical_normalize(&canon.join(rest)))
}

/// write／edit 的分類：工具參數 `path`（相容 `file_path`）在工作目錄外時回
/// `FileEditOutsideWorkingDirs`，其餘（含未帶路徑）回 `FileEdit`。
pub fn classify_file_edit(args: &serde_json::Value, cwd: &Path) -> ToolClass {
    let raw = args
        .get("path")
        .or_else(|| args.get("file_path"))
        .and_then(serde_json::Value::as_str);
    match raw {
        Some(p) if !within_working_directories(Path::new(p), cwd) => {
            let shown = resolve(Path::new(p), cwd).unwrap_or_else(|| lexical_normalize(&cwd.join(p)));
            ToolClass::FileEditOutsideWorkingDirs(shown)
        }
        _ => ToolClass::FileEdit,
    }
}

/// acceptEdits（含 `Accept` 別名）在未命中規則時的模式矩陣。
pub fn accept_edits_decision(class: ToolClass) -> Decision {
    match class {
        ToolClass::ReadOnly | ToolClass::FileEdit | ToolClass::FsCommandInCwd => Decision::Allow,
        ToolClass::ReadOutsideWorkingDirs(path) => read_outside_prompt(&path),
        ToolClass::FileEditOutsideWorkingDirs(path) => Decision::Prompt {
            reason: format!(
                "ommd requested permissions to write to {}, but you haven't granted it yet.",
                path.display()
            ),
        },
        ToolClass::Other => Decision::Prompt {
            reason: "AcceptEdits mode only automatically allows read-only tools, file editing, and fs commands within working directory".to_string(),
        },
    }
}

/// read／glob／grep 的分類（D-067）：讀取目標在工作目錄外時回 `ReadOutsideWorkingDirs`，
/// 其餘（含未帶路徑＝cwd）回 `ReadOnly`。`~` 開頭但沒有 home 時視為範圍外（fail-closed）。
pub fn classify_read(tool_name: &str, args: &serde_json::Value, cwd: &Path, home: Option<&Path>) -> ToolClass {
    let Some(raw) = read_target(tool_name, args) else {
        return ToolClass::ReadOnly;
    };
    let Some(target) = expand_home(raw, home) else {
        return ToolClass::ReadOutsideWorkingDirs(PathBuf::from(raw));
    };
    if within_working_directories(&target, cwd) {
        return ToolClass::ReadOnly;
    }
    let shown = resolve(&target, cwd).unwrap_or_else(|| lexical_normalize(&cwd.join(&target)));
    ToolClass::ReadOutsideWorkingDirs(shown)
}

/// 各工具的讀取路徑參數：read 取 `path`（相容 `file_path`）；grep 取 `path`；
/// glob 取 `path`，沒有時取 `pattern` 第一個含萬用字元的元件之前的目錄。
fn read_target<'a>(tool_name: &str, args: &'a serde_json::Value) -> Option<&'a str> {
    let get = |key: &str| args.get(key).and_then(serde_json::Value::as_str).filter(|s| !s.is_empty());
    match tool_name {
        "read" => get("path").or_else(|| get("file_path")),
        "grep" => get("path"),
        "glob" => get("path").or_else(|| get("pattern").map(glob_base)),
        _ => None,
    }
}

/// glob pattern 中第一個含萬用字元（`*?[{`）的元件之前的目錄；無萬用字元時回整個 pattern。
pub fn glob_base(pattern: &str) -> &str {
    let Some(i) = pattern.find(['*', '?', '[', '{']) else {
        return pattern;
    };
    match pattern[..i].rfind('/') {
        Some(0) => "/",
        Some(j) => &pattern[..j],
        None => "",
    }
}

/// `~`／`~/x` 展開到 home；沒有 home 時回 None。其餘原樣。
fn expand_home(raw: &str, home: Option<&Path>) -> Option<PathBuf> {
    if raw == "~" {
        return home.map(Path::to_path_buf);
    }
    match raw.strip_prefix("~/") {
        Some(rest) => home.map(|h| h.join(rest)),
        None => Some(PathBuf::from(raw)),
    }
}

/// 工作目錄外讀取的提示（對標 CC 訊息）。
pub fn read_outside_prompt(path: &Path) -> Decision {
    Decision::Prompt {
        reason: format!(
            "ommd requested permissions to read from {}, but you haven't granted it yet.",
            path.display()
        ),
    }
}

/// Manual／Plan 在未命中規則時的模式矩陣：工作目錄內唯讀放行、工作目錄外讀取依 CC 提示，
/// 其餘以 `reason` 提示。
pub fn read_allow_or_prompt(class: ToolClass, reason: &str) -> Decision {
    match class {
        ToolClass::ReadOnly => Decision::Allow,
        ToolClass::ReadOutsideWorkingDirs(path) => read_outside_prompt(&path),
        _ => Decision::Prompt {
            reason: reason.to_string(),
        },
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod read_tests;
