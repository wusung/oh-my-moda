//! 「不再詢問」產生的規則存檔（REQ-316 FR-316-15～17，SA-355 B2a）。
//!
//! 位置見 [`settings_path`]：worktree 用主 checkout，repo 內用 repo 根目錄，其他用工作目錄。
//! 只改 `permissions.allow`，其他欄位保留；原檔無法安全解讀、或路徑經過符號連結時不寫入。

mod ignore;
#[cfg(test)]
mod tests;

pub use ignore::{after_create, global_ignore_path, PATTERN as IGNORE_PATTERN};

use crate::file_update::in_place;
use crate::permission_rules::{check_rule_in, RuleList};
use serde_json::{json, Map, Value};
use std::fmt;
use std::io::Write;
use std::path::{Path, PathBuf};

/// 設定檔檔名（位於 `.claude/` 之下）。
pub const FILE_NAME: &str = "settings.local.json";

/// 寫入的結果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SaveOutcome {
    /// 已加入；`created` 為 true 表示這次新建了檔案，呼叫端要接著處理忽略檔（[`after_create`]）。
    Added { created: bool },
    /// 規則已存在，檔案沒有改動。
    AlreadyPresent,
}

/// 存檔失敗的原因；任一種都不改動既有檔案（FR-316-16：呼叫端照樣執行這一次）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SaveError {
    /// 規則語法無效。
    Rule(String),
    /// `.claude` 目錄或設定檔本身是符號連結；不跟隨，避免寫到連結指向的其他位置。
    Link(PathBuf),
    /// 原檔不是 JSON 物件，或 `permissions`、`permissions.allow` 型別不符；為保護手寫內容不覆寫。
    Invalid(String),
    /// 讀寫失敗。
    Io(String),
}

impl fmt::Display for SaveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Rule(reason) => write!(f, "規則無效：{reason}"),
            Self::Link(path) => write!(f, "路徑經過符號連結，不寫入：{}", path.display()),
            Self::Invalid(reason) => write!(f, "{reason}；為保護手寫內容，未覆寫"),
            Self::Io(reason) => f.write_str(reason),
        }
    }
}

/// `cwd` 對應的存檔位置：[`crate::trust::trust_unit`] 之下的 `.claude/settings.local.json`。
pub fn settings_path(cwd: &Path) -> PathBuf {
    crate::trust::trust_unit(cwd).join(".claude").join(FILE_NAME)
}

/// 把 `rule` 加入 `path` 的 `permissions.allow`。規則先經 [`check_rule_in`] 驗證，無效時完全不寫。
pub fn add_allow(path: &Path, rule: &str) -> Result<SaveOutcome, SaveError> {
    add_allows(path, &[rule.to_string()])
}

/// 把 `rules` 一次加入 `path` 的 `permissions.allow`（SA-355 B2b）。全部先驗證，只寫入一次：要嘛全部存入，要嘛都沒存。
/// 已存在的規則不重複；全部都已存在時檔案不改動。
pub fn add_allows(path: &Path, rules: &[String]) -> Result<SaveOutcome, SaveError> {
    crate::restricted::check_write().map_err(|reason| SaveError::Io(reason.to_string()))?;
    for rule in rules {
        check_rule_in(rule, RuleList::Allow).map_err(SaveError::Rule)?;
    }
    let dir = path.parent().ok_or_else(|| SaveError::Io(format!("無效的路徑：{}", path.display())))?;
    reject_links(dir, path)?;
    let existed = std::fs::symlink_metadata(path).is_ok();
    let mut root = if existed { read_object(path)? } else { Map::new() };
    let allow = allow_list(&mut root)?;
    let mut added = false;
    for rule in rules {
        if !allow.iter().any(|v| v.as_str() == Some(rule.as_str())) {
            allow.push(Value::String(rule.clone()));
            added = true;
        }
    }
    if !added {
        return Ok(SaveOutcome::AlreadyPresent);
    }
    write_file(dir, path, &root)?;
    Ok(SaveOutcome::Added { created: !existed })
}

/// `.claude` 目錄與設定檔本身都不得是符號連結。
fn reject_links(dir: &Path, path: &Path) -> Result<(), SaveError> {
    for target in [dir, path] {
        if std::fs::symlink_metadata(target).is_ok_and(|m| m.file_type().is_symlink()) {
            return Err(SaveError::Link(target.to_path_buf()));
        }
    }
    Ok(())
}

/// 讀取既有檔案；不是 JSON 物件就回傳錯誤，不當作空檔。
fn read_object(path: &Path) -> Result<Map<String, Value>, SaveError> {
    let text = std::fs::read_to_string(path).map_err(|e| SaveError::Io(format!("無法讀取 {}：{e}", path.display())))?;
    match serde_json::from_str::<Value>(&text) {
        Ok(Value::Object(map)) => Ok(map),
        Ok(_) => Err(SaveError::Invalid(format!("{} 的頂層必須是 JSON 物件", path.display()))),
        Err(e) => Err(SaveError::Invalid(format!("{} 不是合法的 JSON（{e}）", path.display()))),
    }
}

/// 取得（必要時建立）`permissions.allow`；型別不符時回傳錯誤。
fn allow_list(root: &mut Map<String, Value>) -> Result<&mut Vec<Value>, SaveError> {
    let permissions = root.entry("permissions").or_insert_with(|| json!({}));
    let permissions = permissions
        .as_object_mut()
        .ok_or_else(|| SaveError::Invalid("permissions 必須是 JSON 物件".to_string()))?;
    let allow = permissions.entry("allow").or_insert_with(|| json!([]));
    allow
        .as_array_mut()
        .ok_or_else(|| SaveError::Invalid("permissions.allow 必須是陣列".to_string()))
}

/// 既有檔案原地寫入（權限不變）；不存在時以同目錄暫存檔寫入後改名。
fn write_file(dir: &Path, path: &Path, root: &Map<String, Value>) -> Result<(), SaveError> {
    let io = |e: std::io::Error| SaveError::Io(format!("無法寫入 {}：{e}", path.display()));
    std::fs::create_dir_all(dir).map_err(io)?;
    let mut text = serde_json::to_string_pretty(root).map_err(|e| SaveError::Io(format!("無法序列化設定：{e}")))?;
    text.push('\n');
    if in_place::overwrite(path, text.as_bytes(), None).map_err(io)? {
        return Ok(());
    }
    let mut tmp = tempfile::NamedTempFile::new_in(dir).map_err(io)?;
    tmp.write_all(text.as_bytes()).map_err(io)?;
    tmp.persist(path).map_err(|e| io(e.error))?;
    Ok(())
}
