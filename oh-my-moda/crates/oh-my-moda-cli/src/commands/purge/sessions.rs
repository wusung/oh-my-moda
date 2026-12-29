//! ommd's own sessions and their plan files (REQ-069 FR-069-12, FR-069-14).
//!
//! A session is `<uuid>.messages.jsonl` plus the record `<uuid>.json`; only the
//! record says which project it belongs to. A session whose project cannot be
//! determined is never guessed: `purge <path>` keeps and counts it.

use super::PurgeItem;
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};
use uuid::Uuid;

const RECORD_EXT: &str = ".json";
const TRANSCRIPT_EXT: &str = ".messages.jsonl";

#[derive(Clone, Copy)]
pub(super) enum Scope<'a> {
    /// Sessions started in this directory (a canonical path) or below it.
    Project(&'a Path),
    All,
}

/// Sessions to delete, and those kept because their project is unknown.
#[derive(Default)]
pub(super) struct Found {
    /// Working directory → its sessions.
    pub(super) groups: BTreeMap<String, Vec<PurgeItem>>,
    pub(super) kept: Kept,
}

/// Number of sessions kept, by reason.
#[derive(Debug, Default, PartialEq)]
pub(super) struct Kept {
    pub(super) no_cwd: usize,
    pub(super) bad_record: usize,
    pub(super) no_record: usize,
}

pub(super) enum Unknown {
    NoCwd,
    BadRecord,
    NoRecord,
}

impl Kept {
    pub(super) fn add(&mut self, reason: Unknown) {
        match reason {
            Unknown::NoCwd => self.no_cwd += 1,
            Unknown::BadRecord => self.bad_record += 1,
            Unknown::NoRecord => self.no_record += 1,
        }
    }

    pub(super) fn total(&self) -> usize {
        self.no_cwd + self.bad_record + self.no_record
    }
}

/// Find the sessions in `dir` covered by `scope`, with their plan files in `plans_dir`.
/// A missing directory is empty; an unreadable one is an error, never "nothing to delete".
pub(super) fn find(dir: &Path, plans_dir: &Path, scope: Scope) -> Result<Found, String> {
    let names = file_names(dir)?;
    let plans = file_names(plans_dir)?;
    let ids: BTreeSet<&str> = names.iter().filter_map(|name| session_id(name)).collect();
    let mut found = Found::default();
    for id in ids {
        let (record, transcript) = (format!("{id}{RECORD_EXT}"), format!("{id}{TRANSCRIPT_EXT}"));
        let owner = if names.contains(&record) { owner(&dir.join(&record)) } else { Err(Unknown::NoRecord) };
        let group = match (scope, owner) {
            (Scope::Project(project), Ok(cwd)) if !cwd.starts_with(project) => continue,
            (Scope::Project(_), Err(reason)) => {
                found.kept.add(reason);
                continue;
            }
            (_, Ok(cwd)) => cwd.display().to_string(),
            (Scope::All, Err(_)) => "(unknown project)".to_string(),
        };
        // Deletion order: the record goes last (see `delete`).
        let mut files: Vec<PathBuf> =
            plans.iter().filter(|name| is_plan_of(name, id)).map(|name| plans_dir.join(name)).collect();
        files.extend([transcript, record].iter().filter(|name| names.contains(*name)).map(|name| dir.join(name)));
        found.groups.entry(group).or_default().push(PurgeItem { category: "session", path: dir.join(id), files });
    }
    Ok(found)
}

/// Delete a session's files. The record is kept when anything else could not be
/// deleted: without it, the next purge could not tell whose session this is.
pub(super) fn delete(files: &[PathBuf]) -> Result<(), String> {
    let mut errors: Vec<String> = Vec::new();
    for file in files {
        let is_record = file.extension().is_some_and(|ext| ext == "json");
        if is_record && !errors.is_empty() {
            errors.push(format!("kept {} so that purge can be retried", file.display()));
            break;
        }
        match fs::remove_file(file) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => {
                errors.push(format!("failed to remove file {}: {e}", file.display()));
            }
            _ => {}
        }
    }
    if errors.is_empty() { Ok(()) } else { Err(errors.join("; ")) }
}

/// The names in `dir` that are valid Unicode; ommd creates no others.
pub(super) fn file_names(dir: &Path) -> Result<BTreeSet<String>, String> {
    let read = || -> io::Result<BTreeSet<String>> {
        let mut names = BTreeSet::new();
        for entry in fs::read_dir(dir)? {
            names.extend(entry?.file_name().into_string().ok());
        }
        Ok(names)
    };
    match read() {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(BTreeSet::new()),
        result => result.map_err(|e| format!("failed to read {}: {e}", dir.display())),
    }
}

/// The id in a session file name. Other files in the directory (e.g.
/// `usage-snapshot.json`) are not sessions.
fn session_id(name: &str) -> Option<&str> {
    let id = name.strip_suffix(TRANSCRIPT_EXT).or_else(|| name.strip_suffix(RECORD_EXT))?;
    // Length 36: only the hyphenated form ommd writes.
    (id.len() == 36 && Uuid::parse_str(id).is_ok()).then_some(id)
}

/// `<session-id>-<seq>.md`
fn is_plan_of(name: &str, id: &str) -> bool {
    let seq = name.strip_prefix(id).and_then(|rest| rest.strip_prefix('-')).and_then(|rest| rest.strip_suffix(".md"));
    seq.is_some_and(|seq| !seq.is_empty() && seq.bytes().all(|b| b.is_ascii_digit()))
}

/// The normalized working directory in a session record.
pub(super) fn owner(record: &Path) -> Result<PathBuf, Unknown> {
    #[derive(Deserialize)]
    struct Record {
        cwd: Option<String>,
    }
    let raw = fs::read(record).map_err(|_| Unknown::BadRecord)?;
    let record: Record = serde_json::from_slice(&raw).map_err(|_| Unknown::BadRecord)?;
    let cwd = PathBuf::from(record.cwd.ok_or(Unknown::NoCwd)?);
    if !cwd.is_absolute() {
        return Err(Unknown::NoCwd);
    }
    match fs::canonicalize(&cwd) {
        Ok(path) => Ok(path),
        // U+FFFD: the real path was not valid Unicode and is lost.
        Err(e) if is_missing(&e) && !cwd.to_string_lossy().contains('\u{fffd}') => Ok(normalize(&cwd)),
        Err(_) => Err(Unknown::NoCwd),
    }
}

fn is_missing(e: &io::Error) -> bool {
    matches!(e.kind(), io::ErrorKind::NotFound | io::ErrorKind::NotADirectory)
}

/// Resolve `.` and `..` without the file system, for directories that are gone.
fn normalize(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other),
        }
    }
    out
}

#[cfg(test)]
mod tests;
