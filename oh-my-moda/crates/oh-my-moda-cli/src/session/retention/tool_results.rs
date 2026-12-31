//! 存檔工具輸出與子代理紀錄檔的保留期清理（SA-314、SA-347；REQ-294 FR-294-07）。
//!
//! `<sessions 目錄>/<id>/` 的 `tool-results` 與 `subagents` 在下列情況刪除：本次 sweep 刪除了該 session 的紀錄；
//! 或沒有對應的會話紀錄，且其中最後一次修改已超過保留期。不認得的內容保留，不跟隨符號連結。
use super::scratchpad::{has_session_data, modified_since, own_subdirs};
use super::SweepStats;
use oh_my_moda_agent::tool::output_limit::store::{has_own_data, remove_session_results};
use std::path::Path;

pub(super) fn sweep(sessions_dir: &Path, expired: &[String], period_secs: u64, now: u64, stats: &mut SweepStats) {
    for dir in own_subdirs(sessions_dir).into_iter().filter(|d| has_own_data(d)) {
        let Some(id) = dir.file_name().and_then(|n| n.to_str()) else { continue };
        if has_session_data(sessions_dir, id) {
            continue;
        }
        stats.candidates += 1;
        let recent = if expired.iter().any(|e| e == id) { Some(false) } else { modified_since(&dir, now.saturating_sub(period_secs)) };
        match recent {
            Some(false) => match remove_session_results(sessions_dir, id) {
                Ok(removed) => stats.deleted += u64::from(removed),
                Err(_) => stats.errors += 1,
            },
            Some(true) => {}
            None => stats.skipped += 1,
        }
    }
}

#[cfg(all(test, unix))]
mod tests;
