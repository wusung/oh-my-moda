//! What `ommd purge` tells the user besides the list of items: running sessions
//! and the data it leaves behind (REQ-069 FR-069-12 (b)(d), FR-069-13, FR-069-14).

use super::sessions::{Kept, Scope};
use super::stores::{Kind, Store, is_project};
use super::{background, show_item};
use oh_my_moda_config::plans_dir::resolve_plans_dir;
use oh_my_moda_config::settings::Settings;
use oh_my_moda_config::trust;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Default)]
pub(super) struct Notes {
    pub(super) kept: Kept,
    pub(super) has_sessions: bool,
    /// `permissions.plansDirectory`, unless it is the default directory.
    pub(super) custom_plans_dir: Option<PathBuf>,
    /// Background sessions whose project is unknown.
    pub(super) background_kept: Kept,
    /// Short ids of the running background sessions, which are kept.
    pub(super) background_running: Vec<String>,
    /// Output files of background sessions outside their directory.
    pub(super) other_logs: Vec<PathBuf>,
    /// Directories of deleted sessions that keep files ommd did not create.
    pub(super) other_files: Vec<PathBuf>,
    pub(super) entries: EntryNotes,
}

/// About the entries in the user's own files (FR-069-16).
#[derive(Default)]
pub(super) struct EntryNotes {
    /// Removing the trusted folders means that ommd asks about them again.
    asks_trust: bool,
    /// The project stays trusted through a parent folder or its main checkout.
    still_trusted: bool,
    /// `~/.ommd.json` entries for folders inside the project.
    inside: usize,
}

impl EntryNotes {
    pub(super) fn new(home: &Path, stores: &[Store], scope: Scope) -> Self {
        let find = |kind| stores.iter().find(|store| store.kind == kind);
        let (Some(state), Some(trusted)) = (find(Kind::OmmdJson), find(Kind::TrustedFolders)) else {
            return Self::default();
        };
        let Scope::Project(project) = scope else {
            return Self { asks_trust: !trusted.keys.is_empty(), ..Self::default() };
        };
        let still_trusted = trust::trusted_without(home, project, |folder| is_project(folder.as_os_str(), project));
        Self {
            asks_trust: trusted.has_project(project) && !still_trusted,
            still_trusted,
            inside: state.count_below(project),
        }
    }
}

impl Notes {
    /// Whether there is remaining info to print (besides the three unconditional
    /// lines printed by `print_remaining`). Used to decide whether to call
    /// `print_remaining` when `all_items` is empty and exit code is 1:
    /// * print when there are kept items (stdout may be non-empty; tests assert
    ///   on stdout+stderr combined);
    /// * do not print when there is truly no data, keeping stdout empty (AC-069-05).
    pub(super) fn has_remaining(&self) -> bool {
        self.kept.total() > 0
            || self.background_kept.total() > 0
            || !self.background_running.is_empty()
            || !self.other_logs.is_empty()
            || !self.other_files.is_empty()
            || self.entries.inside > 0
            || self.entries.still_trusted
            || self.custom_plans_dir.is_some()
    }

    /// Shown before anything is deleted.
    pub(super) fn print_reminder(&self) {
        if self.has_sessions {
            println!("Note: sessions that are still running keep writing to disk; exit them before purging.");
        }
        if self.entries.asks_trust {
            println!("Note: once its entry in ~/.config/ommd/trusted-folders is removed, ommd asks again whether to trust a folder.");
        }
    }

    /// Data that stays, for the plan and the summary.
    pub(super) fn print_remaining(&self) {
        print_kept(&self.kept, "session(s)");
        print_kept(&self.background_kept, "background session(s)");
        for short_id in &self.background_running {
            background::print_running(short_id);
        }
        for log in &self.other_logs {
            show_item("Not deleted: background session output outside its directory: ", log.display().to_string());
        }
        for dir in &self.other_files {
            show_item("Not deleted: files that ommd did not create in ", dir.display().to_string());
        }
        if self.entries.inside > 0 {
            println!(
                "Not deleted: {} project entr{} in ~/.ommd.json for folders inside this project, which may contain MCP server settings and secrets. Purge each folder to remove them.",
                self.entries.inside,
                if self.entries.inside == 1 { "y" } else { "ies" }
            );
        }
        if self.entries.still_trusted {
            println!("Not deleted: ~/.config/ommd/trusted-folders lists a parent folder or the main checkout, so this folder stays trusted.");
        }
        if let Some(dir) = &self.custom_plans_dir {
            show_item("Not deleted: plan files in permissions.plansDirectory: ", dir.display().to_string());
        }
        println!(
            "Not deleted: ~/.moda/checkpoints and ~/.moda/paste-cache may still contain project content."
        );
        println!(
            "Not deleted: ~/.claude/usage-data (or the directory set by OMMD_USAGE_DATA_DIR) may still contain project content from `ommd insights`."
        );
        println!("Not deleted: scratchpads; they are cleared after the retention period (cleanupPeriodDays).");
    }
}

fn print_kept(kept: &Kept, what: &str) {
    if kept.total() == 0 {
        return;
    }
    let Kept { no_cwd, bad_record, no_record } = *kept;
    let reasons: Vec<String> = [
        (no_cwd, "without a usable working directory"),
        (bad_record, "with an unreadable record"),
        (no_record, "without a record"),
    ]
    .iter()
    .filter(|(count, _)| *count > 0)
    .map(|(count, reason)| format!("{count} {reason}"))
    .collect();
    println!(
        "Kept {} {what} whose project is unknown: {}. Only `ommd purge --all` deletes them.",
        kept.total(),
        reasons.join(", ")
    );
}

/// `permissions.plansDirectory` as set for the current directory, if it is not `default`.
pub(super) fn custom_plans_dir(default: &Path) -> Option<PathBuf> {
    let settings = Settings::load_with_report(false).settings;
    let dir = resolve_plans_dir(&settings.permissions.plans_directory).ok()?;
    let dir = std::path::absolute(&dir).unwrap_or(dir);
    let same = dir == default || matches!((fs::canonicalize(&dir), fs::canonicalize(default)), (Ok(a), Ok(b)) if a == b);
    (!same).then_some(dir)
}
