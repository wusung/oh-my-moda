//! scratchpad 的保留期清理（REQ-197 FR-197-04、AC-197-06）。
//!
//! `<tree>/<專案>/<session-id>` 在下列情況整個刪除：
//! - 本次 sweep 刪除了該 session 的紀錄；或
//! - 沒有對應的會話紀錄（例如 `ommd purge` 先刪了），且整棵目錄最後一次修改已超過保留期。
//!   看整棵而非只看目錄本身：改寫既有檔案不會更新上層目錄的 mtime，
//!   只看目錄會刪掉仍在使用的 scratchpad（例如 `--no-session-persistence`）。
//!
//! 全程不跟隨符號連結；只處理屬於目前使用者、且含 `scratchpad` 子目錄的 `<session-id>` 目錄。
use super::{mtime_unix, SweepStats};
use oh_my_moda_agent::scratchpad::is_own_dir;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub(super) fn sweep(tree: &Path, sessions_dir: &Path, expired: &[String], period_secs: u64, now: u64, stats: &mut SweepStats) {
    if !is_own_dir(tree) {
        return;
    }
    let projects = own_subdirs(tree);
    // 先刪已知的 session：樹很大時，短命命令可能等不到下面的完整掃描結束。
    for id in expired.iter().filter(|id| !has_session_data(sessions_dir, id)) {
        for dir in projects.iter().map(|p| p.join(id)).filter(|d| is_session_dir(d)) {
            stats.candidates += 1;
            remove_tree(&dir, stats);
        }
    }
    for dir in projects.iter().flat_map(|p| own_subdirs(p)).filter(|d| is_session_dir(d)) {
        let Some(id) = dir.file_name().and_then(|n| n.to_str()) else { continue };
        if has_session_data(sessions_dir, id) {
            continue;
        }
        stats.candidates += 1;
        match modified_since(&dir, now.saturating_sub(period_secs)) {
            Some(false) => remove_tree(&dir, stats),
            Some(true) => {}
            None => stats.skipped += 1,
        }
    }
}

fn is_session_dir(dir: &Path) -> bool {
    is_own_dir(dir) && is_own_dir(&dir.join("scratchpad"))
}

/// 會話紀錄或逐字稿任一還在（含無法解析的紀錄）；無法確認時視為還在。
pub(super) fn has_session_data(sessions_dir: &Path, id: &str) -> bool {
    ["json", "messages.jsonl"].iter().any(|ext| sessions_dir.join(format!("{id}.{ext}")).try_exists().unwrap_or(true))
}

pub(super) fn own_subdirs(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(dir) else { return Vec::new() };
    entries.flatten().map(|e| e.path()).filter(|p| is_own_dir(p)).collect()
}

/// `path` 或其下任何項目的 mtime 是否不早於 `cutoff`；有項目無法讀取 → `None`。
pub(super) fn modified_since(path: &Path, cutoff: u64) -> Option<bool> {
    if mtime_unix(path)? >= cutoff {
        return Some(true);
    }
    if fs::symlink_metadata(path).ok()?.is_dir() {
        for entry in fs::read_dir(path).ok()? {
            if modified_since(&entry.ok()?.path(), cutoff)? {
                return Some(true);
            }
        }
    }
    Some(false)
}

/// `remove_dir_all` 不跟隨連結，只移除連結本身。NotFound（並發 sweep 已刪）不算錯誤。
fn remove_tree(dir: &Path, stats: &mut SweepStats) {
    match fs::remove_dir_all(dir) {
        Ok(()) => stats.deleted += 1,
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(_) => stats.errors += 1,
    }
}

#[cfg(test)]
mod tests;
