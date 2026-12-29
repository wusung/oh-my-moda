//! What `ommd purge` tells the user besides the list of items: running sessions
//! and the data it leaves behind (REQ-069 FR-069-12 (b)(d), FR-069-13, FR-069-14).

use super::sessions::Kept;
use super::{background, show_item};
use oh_my_moda_config::plans_dir::resolve_plans_dir;
use oh_my_moda_config::settings::Settings;
use std::fs;
use std::path::{Path, PathBuf};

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
}

impl Notes {
    /// Shown before anything is deleted.
    pub(super) fn print_reminder(&self) {
        if self.has_sessions {
            println!("Note: sessions that are still running keep writing to disk; exit them before purging.");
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
        if let Some(dir) = &self.custom_plans_dir {
            show_item("Not deleted: plan files in permissions.plansDirectory: ", dir.display().to_string());
        }
        println!(
            "Not deleted: ~/.moda/checkpoints and ~/.moda/paste-cache may still contain project content."
        );
        println!(
            "Not deleted: ~/.claude/usage-data (or the directory set by OMMD_USAGE_DATA_DIR) may still contain project content from `ommd insights`."
        );
        println!("Not deleted: project entries in ~/.ommd.json; they may contain MCP server settings and secrets.");
        println!("Not deleted: trusted folders in ~/.config/ommd/trusted-folders.");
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
