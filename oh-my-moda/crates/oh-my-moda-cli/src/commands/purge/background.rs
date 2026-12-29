//! Background sessions of a project (SA-344; REQ-069 FR-069-15).
//!
//! A background session is the record `<uuid>.json` plus its output `<uuid>.log`.
//! Running ones are kept: their process still needs both files.

use super::PurgeItem;
use super::sessions::{self, Kept, Scope, Unknown};
use crate::commands::background::BackgroundSessionRecord;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use uuid::Uuid;

pub(super) const CATEGORY: &str = "background session";
const RECORD_EXT: &str = ".json";
const LOG_EXT: &str = ".log";

/// Background sessions to delete, and what stays.
#[derive(Default)]
pub(super) struct Found {
    /// Working directory → its background sessions.
    pub(super) groups: BTreeMap<String, Vec<PurgeItem>>,
    pub(super) kept: Kept,
    /// Short ids of the running ones.
    pub(super) running: Vec<String>,
    /// Output files recorded outside the directory; never deleted.
    pub(super) other_logs: Vec<PathBuf>,
}

/// Find the background sessions in `dir` covered by `scope`.
pub(super) fn find(dir: &Path, scope: Scope) -> Result<Found, String> {
    let names = sessions::file_names(dir)?;
    let ids: BTreeSet<&str> = names.iter().filter_map(|name| background_id(name)).collect();
    let mut found = Found::default();
    for id in ids {
        let (record_name, log_name) = (format!("{id}{RECORD_EXT}"), format!("{id}{LOG_EXT}"));
        let record = names.contains(&record_name).then(|| read(&dir.join(&record_name)));
        let owner = match &record {
            None => Err(Unknown::NoRecord),
            Some(None) => Err(Unknown::BadRecord),
            Some(Some(_)) => sessions::owner(&dir.join(&record_name)),
        };
        let group = match (scope, owner) {
            (Scope::Project(project), Ok(cwd)) if !cwd.starts_with(project) => continue,
            (Scope::Project(_), Err(reason)) => {
                found.kept.add(reason);
                continue;
            }
            (_, Ok(cwd)) => cwd.display().to_string(),
            (Scope::All, Err(_)) => "(unknown project)".to_string(),
        };
        if let Some(record) = record.flatten() {
            if is_running(&record) {
                found.running.push(id[..8].to_string());
                continue;
            }
            let log = record.log_path.map(PathBuf::from);
            found.other_logs.extend(log.filter(|log| !is_in(log, dir, &log_name)));
        }
        // Deletion order: the record goes last (see `sessions::delete`).
        let files = [log_name, record_name].iter().filter(|name| names.contains(*name)).map(|name| dir.join(name)).collect();
        found.groups.entry(group).or_default().push(PurgeItem { category: CATEGORY, path: dir.join(id), files });
    }
    Ok(found)
}

/// Delete the files of one background session. Returns false if it has been
/// started again since the plan was made; nothing is deleted then.
pub(super) fn delete(files: &[PathBuf]) -> Result<bool, String> {
    let record = files.iter().find(|file| file.extension().is_some_and(|ext| ext == "json"));
    if let Some(record) = record.and_then(|file| read(file)).filter(is_running) {
        print_running(&record.short_id);
        return Ok(false);
    }
    sessions::delete(files).map(|()| true)
}

pub(super) fn print_running(short_id: &str) {
    super::show_item("Kept: ", format!("background session {short_id} is running; run `ommd stop {short_id}`, then purge again."));
}

/// A record without a pid has only just been created (FR-069-15 (d)).
fn is_running(record: &BackgroundSessionRecord) -> bool {
    record.live_status() == "running"
}

fn read(record: &Path) -> Option<BackgroundSessionRecord> {
    serde_json::from_slice(&fs::read(record).ok()?).ok()
}

/// Whether `log` names the file `name` in `dir`, without following a symlink at `log` itself.
fn is_in(log: &Path, dir: &Path, name: &str) -> bool {
    let Some(parent) = log.parent().filter(|_| log.file_name().is_some_and(|n| n == name)) else { return false };
    parent == dir || matches!((fs::canonicalize(parent), fs::canonicalize(dir)), (Ok(a), Ok(b)) if a == b)
}

/// The id in a background session file name; other files in the directory are left alone.
fn background_id(name: &str) -> Option<&str> {
    let id = name.strip_suffix(LOG_EXT).or_else(|| name.strip_suffix(RECORD_EXT))?;
    (id.len() == 36 && Uuid::parse_str(id).is_ok()).then_some(id)
}

#[cfg(test)]
mod tests;
