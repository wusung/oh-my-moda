//! 主 checkout 的 `settings.local.json`（REQ-316 FR-316-15；SA-355 B2a）。
//!
//! 從 worktree 或子目錄啟動時，[`crate::local_rules::settings_path`] 指向 repo 根目錄的同名檔。
//! 這個檔案插在候選清單中 `local` 項目的下一位（[`with_main_local`]），之後走原有的合併流程：
//! 信任（D-114）、沙箱鎖定（FR-073-09）、無效規則過濾、fail-closed 都與 cwd 的 local 檔相同。
//! 讀入後只保留 `permissions` 的 allow、ask、deny（[`reduce`]），其他鍵不生效。
//! `candidate_settings_paths` 本身不變，其他模組的清單不受影響。

use super::{layer_merge, Settings};
use crate::link_registry;
use serde_json::{Map, Value};
use std::path::{Path, PathBuf};

/// 在 `candidates`（高→低）的 `local` 項目之後插入主 checkout 的檔案。沒有 `local` 項目（例：
/// `--setting-sources` 未含 local）、檔案不存在、或與 `cwd` 的 local 檔是同一個時不插入。
pub(super) fn with_main_local(mut candidates: Vec<(String, PathBuf)>, cwd: &Path) -> Vec<(String, PathBuf)> {
    let Some(at) = candidates.iter().position(|(layer, _)| layer == "local") else {
        return candidates;
    };
    let path = crate::local_rules::settings_path(cwd);
    if link_registry::exists(&path) && !is_cwd_local_file(&path, cwd) {
        candidates.insert(at + 1, ("local".to_string(), path));
    }
    candidates
}

/// `path` 是否為 `dir` 對應的主 checkout 檔案（與 [`with_main_local`] 以同一個 `dir` 插入的值完全相同）。
/// cwd 的 local 項目是相對路徑，不會符合。呼叫端必須傳入與插入時相同的目錄。
/// `dir` 本身就是存檔位置（repo 根目錄，或非 repo 目錄）時，cwd 自己的 local 檔也會符合路徑，
/// 此時不算主 checkout 檔案：否則 [`reduce`] 會丟掉頂層的 `allowedTools`（SA-355 B2a 修正）。
pub(super) fn is_main_local(layer: &str, path: &Path, dir: &Path) -> bool {
    layer == "local"
        && path.is_absolute()
        && path == crate::local_rules::settings_path(dir)
        && !is_cwd_local_file(path, dir)
}

#[cfg(test)]
mod tests;

/// 只保留 `permissions` 的 allow、ask、deny。型別錯誤的 `permissions` 原樣留下，由 `from_obj` 判為 fail-closed。
pub(super) fn reduce(mut obj: Map<String, Value>) -> Map<String, Value> {
    let mut out = Map::new();
    if let Some(permissions) = obj.remove("permissions") {
        let permissions = match permissions {
            Value::Object(mut map) => {
                map.retain(|key, _| matches!(key.as_str(), "allow" | "ask" | "deny"));
                Value::Object(map)
            }
            other => other,
        };
        out.insert("permissions".to_string(), permissions);
    }
    out
}

/// `/permissions` 用：讀取並縮減後解析。
pub(super) fn parse(path: &Path, layer: &str) -> anyhow::Result<super::from_file::ParsedSettings> {
    Ok(Settings::from_obj(reduce(layer_merge::read_obj(path)?), path, layer))
}

/// 與 cwd 的 `.claude/settings.local.json` 是同一個檔案。
fn is_cwd_local_file(path: &Path, cwd: &Path) -> bool {
    let local = cwd.join(".claude").join(crate::local_rules::FILE_NAME);
    match (path.canonicalize(), local.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => path == local,
    }
}
