//! `ommd purge` — delete local project data (REQ-069).
//!
//! Deletes a project's transcripts, tasks, file history, its ommd sessions with
//! their plan files and saved tool output, its finished background sessions, its entries in
//! `~/.claude.json` and `~/.ommd.json`, and its line in the trusted folders list. Supports `--all`,
//! `--dry-run`, `-i/--interactive`, `-y/--yes`.

mod background;
mod claude_json;
mod entries;
mod notes;
mod sessions;
mod stores;
mod target;
mod tool_results;

use crate::commands::background::BackgroundSessionStore;
use notes::{EntryNotes, Notes};
use oh_my_moda_agent::prompt_text::prompt_text;
use oh_my_moda_cli::session::SessionStore;
use oh_my_moda_config::plans_dir::resolve_plans_dir;
use oh_my_moda_ui::stdin_gate::ask_line;
use sessions::Scope;
use std::fs;
use std::io::{self, IsTerminal, Write};
use std::path::{Path, PathBuf};
use stores::{Backup, Kind, Store, Which};

/// Subcommand arguments for `purge`.
#[derive(Debug, clap::Args)]
pub(crate) struct PurgeArgs {
    /// Project path to purge (defaults to current directory).
    #[arg(value_name = "PATH")]
    path: Option<PathBuf>,

    /// Purge all projects (mutually exclusive with PATH).
    #[arg(long)]
    all: bool,

    /// Only list items that would be deleted; do not delete anything.
    #[arg(long)]
    dry_run: bool,

    /// Prompt before deleting each item (y/N, default N).
    #[arg(short = 'i', long)]
    interactive: bool,

    /// Skip confirmation prompts.
    #[arg(short = 'y', long)]
    yes: bool,
}

/// One deletable item discovered for a project.
#[derive(Debug, Clone)]
struct PurgeItem {
    category: &'static str,
    path: PathBuf,
    /// The files of a session, in deletion order; empty if `path` itself is deleted.
    files: Vec<PathBuf>,
}

impl PurgeItem {
    fn new(category: &'static str, path: PathBuf) -> Self {
        Self { category, path, files: Vec::new() }
    }

    /// Returns false if the item had to be kept (a background session that is running again).
    fn delete(&self) -> Result<bool, String> {
        if self.category == background::CATEGORY {
            return background::delete(&self.files);
        }
        let result = if self.files.is_empty() { delete_path(&self.path) } else { sessions::delete(&self.files) };
        result.map(|()| true)
    }

    /// Print the files of a session, one per line.
    fn show_files(&self, indent: &str) {
        for file in &self.files {
            show_item(indent, file.display().to_string());
        }
    }
}

/// Result of attempting to delete one item.
#[derive(Debug, Clone)]
struct PurgeResult {
    category: &'static str,
    path: PathBuf,
    deleted: bool,
    error: Option<String>,
}

const CLAUDE_JSON_NAME: &str = ".claude.json";
const CLAUDE_DIR_NAME: &str = ".claude";
const PROJECTS_DIR_NAME: &str = "projects";
const TRANSCRIPTS_DIR: &str = "transcripts";
const TASKS_DIR: &str = "tasks";
const FILE_HISTORY_DIR: &str = "file-history";

const DATA_SUBDIRS: [&str; 3] = [TRANSCRIPTS_DIR, TASKS_DIR, FILE_HISTORY_DIR];

/// Entry point for the `purge` subcommand.
pub(crate) fn run(args: PurgeArgs) {
    let home = match dirs::home_dir() {
        Some(h) => h,
        None => {
            eprintln!("Error: cannot determine home directory");
            std::process::exit(1);
        }
    };

    // FR-069-02 / AC-069-05: --all and PATH are mutually exclusive.
    if args.all && args.path.is_some() {
        eprintln!("Error: --all and [path] are mutually exclusive; use either --all or a project path");
        std::process::exit(1);
    }

    // FR-069-05 / AC-069-04: non-interactive without -y/--dry-run → refuse.
    if !args.yes && !args.dry_run && !args.interactive && !io::stdin().is_terminal() {
        eprintln!("Error: refusing to purge in non-interactive mode without -y/--yes or --dry-run");
        std::process::exit(1);
    }

    if args.all {
        run_purge_all(&home, args.dry_run, args.interactive, args.yes);
    } else {
        let path = args.path.as_deref().unwrap_or(Path::new("."));
        run_purge_path(&home, path, args.dry_run, args.interactive, args.yes);
    }
}

/// Purge a single project path.
fn run_purge_path(home: &Path, path: &Path, dry_run: bool, interactive: bool, yes: bool) {
    // FR-069-06: resolve to absolute, normalized path. The directory may be gone.
    let abs = target::resolve(path).unwrap_or_else(|e| {
        eprintln!("Error: {e}; nothing was deleted");
        std::process::exit(1);
    });
    let project_key = project_key_for(&abs);

    // Collect deletable data-directory items. Only ommd's own project data dir
    // (~/.claude/projects/<key>/) is considered: same-named directories in the
    // project root belong to the user (D-165).
    let base = home.join(CLAUDE_DIR_NAME).join(PROJECTS_DIR_NAME).join(&project_key);
    let mut data_items: Vec<PurgeItem> = Vec::new();
    for subdir in DATA_SUBDIRS {
        let p = base.join(subdir);
        if p.exists() {
            data_items.push(PurgeItem::new(subdir, p));
        }
    }

    let stores = load_stores_or_exit(home);
    let mut all_items: Vec<PurgeItem> = data_items;
    let (session_groups, mut notes) = find_sessions_or_exit(Scope::Project(&abs));
    notes.entries = EntryNotes::new(home, &stores, Scope::Project(&abs));
    all_items.extend(session_groups.into_iter().flat_map(|(_, items)| items));
    let with_entry = stores.iter().filter(|store| store.has_project(&abs));
    all_items.extend(with_entry.map(|store| PurgeItem::new(store.kind.category(), store.path.clone())));

    if all_items.is_empty() {
        if notes.background_running.is_empty() {
            // FR-069-06 / AC-069-05: no project data found (path missing, or present but empty)
            // -> exit code 1, message aligned with Claude Code (stderr, stdout empty). --all keeps 0.
            let data_dir = home.join(CLAUDE_DIR_NAME);
            eprintln!(
                "{}",
                prompt_text(
                    "No ommd project data found for ",
                    &format!("{} under {}.", abs.display(), data_dir.display())
                )
            );
            // When there are kept sessions/background jobs/etc., print them too. Only the
            // "truly no data" case requires stdout to be empty (AC-069-05), so skip
            // print_remaining there. Cases with kept items assert on stdout+stderr combined,
            // not on stdout being empty.
            if notes.has_remaining() {
                notes.print_remaining();
            }
            std::process::exit(1);
        }
        println!("No purgeable data found for {}", abs.display());
        notes.print_remaining();
        return;
    }

    notes.print_reminder();
    // Confirm unless dry-run or yes.
    if !dry_run && !yes && !interactive {
        notes.print_remaining();
        if !confirm_single_project(&all_items, &abs) {
            println!("Purge cancelled.");
            return;
        }
    }

    if dry_run {
        print_dry_run_items(&all_items);
        notes.print_remaining();
        println!("\nDry-run: {} item(s) would be deleted.", all_items.len());
        return;
    }

    // Delete data directories one at a time; continue on failure (NFR-069-03).
    let (results, backups) = delete_single_items(&all_items, &abs, interactive, &stores);

    print_summary(&results, &backups);
    notes.print_remaining();
    if results.iter().any(|r| !r.deleted && r.error.is_some()) {
        std::process::exit(1);
    }
}

/// Confirm a summary listing for a single project purge. Returns true on "y".
fn confirm_single_project(items: &[PurgeItem], project_path: &Path) -> bool {
    show_item("The following items will be deleted for ", format!("{}:", project_path.display()));
    for item in items {
        show_item("  - ", format!("{} ({})", item.path.display(), item.category));
        item.show_files("      ");
    }
    prompt_yes_no("Proceed? [y/N] ")
}

/// Print dry-run listing for items (single project).
fn print_dry_run_items(items: &[PurgeItem]) {
    for item in items {
        show_item("Would delete ", format!("{} ({})", item.path.display(), item.category));
        item.show_files("    ");
    }
}

/// Find ommd's own sessions and background sessions, or exit before anything has been deleted.
/// Also changes the working directory to the project, whose settings apply (`/` if it is gone).
fn find_sessions_or_exit(scope: Scope) -> (Vec<(String, Vec<PurgeItem>)>, Notes) {
    let find = || {
        // Resolve before leaving the directory a relative path refers to.
        let dir = std::path::absolute(SessionStore::default_dir()).map_err(|e| e.to_string())?;
        let plans_dir = resolve_plans_dir("").map_err(|e| e.to_string())?;
        let mut found = sessions::find(&dir, &plans_dir, scope)?;
        let has_sessions = !found.groups.is_empty();
        let background = background::find(&BackgroundSessionStore::default_dir(), scope)?;
        for (cwd, items) in background.groups {
            found.groups.entry(cwd).or_default().extend(items);
        }
        if let Scope::Project(project) = scope {
            let project = if project.exists() { project } else { Path::new("/") };
            std::env::set_current_dir(project).map_err(|e| format!("failed to open {}: {e}", project.display()))?;
        }
        let notes = Notes {
            kept: found.kept,
            has_sessions,
            custom_plans_dir: notes::custom_plans_dir(&plans_dir),
            background_kept: background.kept,
            background_running: background.running,
            other_logs: background.other_logs,
            other_files: found.other_files,
            entries: EntryNotes::default(),
        };
        Ok((found.groups.into_iter().collect(), notes))
    };
    find().unwrap_or_else(|e: String| {
        eprintln!("Error: {e}; nothing was deleted");
        std::process::exit(1);
    })
}

/// Delete items for a single project path. Returns per-item results and the backups made.
fn delete_single_items(
    all_items: &[PurgeItem],
    abs: &Path,
    interactive: bool,
    stores: &[Store],
) -> (Vec<PurgeResult>, Vec<Backup>) {
    let mut results: Vec<PurgeResult> = Vec::new();
    let mut backups = Vec::new();
    for item in all_items {
        if interactive {
            item.show_files("  ");
        }
        if interactive && !prompt_yes_no(&format!(
            "Delete {} ({})? [y/N] ",
            item.path.display(),
            item.category
        )) {
            show_item("Skipped: ", format!("{} ({})", item.path.display(), item.category));
            results.push(PurgeResult {
                category: item.category,
                path: item.path.clone(),
                deleted: false,
                error: None,
            });
            continue;
        }

        if let Some(store) = stores.iter().find(|store| store.kind.category() == item.category) {
            let result = store.remove(Which::Project(abs)).map(|backup| backups.extend(backup));
            results.push(PurgeResult {
                category: item.category,
                path: item.path.clone(),
                deleted: result.is_ok(),
                error: result.err().map(|e| e.to_string()),
            });
        } else {
            let result = item.delete();
            results.push(PurgeResult {
                category: item.category,
                path: item.path.clone(),
                deleted: matches!(result, Ok(true)),
                error: result.err().map(|e| e.to_string()),
            });
        }
    }
    (results, backups)
}

/// Purge all projects.
fn run_purge_all(home: &Path, dry_run: bool, interactive: bool, yes: bool) {
    let projects_dir = home.join(CLAUDE_DIR_NAME).join(PROJECTS_DIR_NAME);

    // Discover all projects and their data.
    let stores = load_stores_or_exit(home);
    let (mut project_data_items, orphaned_data_items) = discover_all_projects(home, projects_dir, &stores);
    let entry_count: usize = stores.iter().map(|store| store.keys.len()).sum();
    let (session_groups, mut notes) = find_sessions_or_exit(Scope::All);
    notes.entries = EntryNotes::new(home, &stores, Scope::All);
    project_data_items.extend(session_groups);

    let total_data_items: usize = project_data_items
        .iter()
        .map(|(_, i)| i.len())
        .sum::<usize>()
        + orphaned_data_items.iter().map(|(_, i)| i.len()).sum::<usize>();

    if total_data_items == 0 && entry_count == 0 {
        println!("No purgeable data found for any project.");
        notes.print_remaining();
        return;
    }

    notes.print_reminder();
    // Confirm unless dry-run or yes.
    if !dry_run && !yes && !interactive {
        notes.print_remaining();
        if !confirm_all_purge(
            &project_data_items,
            &orphaned_data_items,
            &stores,
        ) {
            println!("Purge cancelled.");
            return;
        }
    }

    if dry_run {
        print_dry_run_all(&project_data_items, &orphaned_data_items, &stores);
        notes.print_remaining();
        let total = total_data_items + entry_count;
        println!("\nDry-run: {} item(s) would be deleted.", total);
        return;
    }

    // --- Perform deletions ---

    // 1. Delete data directories (NFR-069-03: continue on failure).
    let mut results = delete_all_data_items(&project_data_items, &orphaned_data_items, interactive);

    // 2. Remove the project entries from each file (backup once, write once).
    let mut backups = Vec::new();
    for store in stores.iter().filter(|store| !store.keys.is_empty()) {
        if interactive {
            let (entry_results, backup) = entries::purge_interactively(store);
            results.extend(entry_results);
            backups.extend(backup);
        } else {
            let result = store.remove(Which::All).map(|backup| backups.extend(backup));
            results.push(PurgeResult {
                category: store.kind.category(),
                path: store.path.clone(),
                deleted: result.is_ok(),
                error: result.err(),
            });
        }
    }

    print_summary(&results, &backups);
    notes.print_remaining();
    if results.iter().any(|r| !r.deleted && r.error.is_some()) {
        std::process::exit(1);
    }
}

/// Discover all projects: paths from ~/.claude.json, data items, orphaned dirs.
/// Returns (project_data_items, orphaned_data_items).
fn discover_all_projects(
    home: &Path,
    projects_dir: PathBuf,
    stores: &[Store],
) -> (
    Vec<(String, Vec<PurgeItem>)>,
    Vec<(String, Vec<PurgeItem>)>,
) {
    let mut project_paths: Vec<PathBuf> = Vec::new();
    for key in stores.iter().filter(|store| store.kind == Kind::ClaudeJson).flat_map(|store| &store.keys) {
        if let Ok(p) = std::fs::canonicalize(Path::new(key)) {
            project_paths.push(p);
        } else {
            project_paths.push(PathBuf::from(key));
        }
    }

    // Scan projects dir for orphaned directories not in ~/.claude.json.
    let mut orphaned_dirs: Vec<PathBuf> = Vec::new();
    if projects_dir.exists() {
        if let Ok(entries) = fs::read_dir(&projects_dir) {
            for entry in entries.flatten() {
                let p = entry.path();
                if p.is_dir() {
                    if let Some(key) = p.file_name().and_then(|n| n.to_str()) {
                        let already = project_paths.iter().any(|pp| project_key_for(pp) == key);
                        if !already {
                            orphaned_dirs.push(p);
                        }
                    }
                }
            }
        }
    }

    // Build data items for each project from ~/.claude.json.
    let mut project_data_items: Vec<(String, Vec<PurgeItem>)> = Vec::new();
    for abs in &project_paths {
        let label = abs.to_string_lossy().to_string();
        let project_key = project_key_for(abs);
        let project_base = home.join(CLAUDE_DIR_NAME).join(PROJECTS_DIR_NAME).join(&project_key);
        let mut items: Vec<PurgeItem> = Vec::new();
        for subdir in DATA_SUBDIRS {
            let p = project_base.join(subdir);
            if p.exists() {
                items.push(PurgeItem::new(subdir, p));
            }
        }
        project_data_items.push((label, items));
    }

    // Build data items for orphaned directories.
    let mut orphaned_data_items: Vec<(String, Vec<PurgeItem>)> = Vec::new();
    for dir in &orphaned_dirs {
        let label = format!("(orphaned: {})", dir.display());
        let mut items: Vec<PurgeItem> = Vec::new();
        for subdir in DATA_SUBDIRS {
            let p = dir.join(subdir);
            if p.exists() {
                items.push(PurgeItem::new(subdir, p));
            }
        }
        orphaned_data_items.push((label, items));
    }

    (project_data_items, orphaned_data_items)
}

/// Print dry-run listing for --all purge.
fn print_dry_run_all(
    project_data_items: &[(String, Vec<PurgeItem>)],
    orphaned_data_items: &[(String, Vec<PurgeItem>)],
    stores: &[Store],
) {
    for (label, items) in project_data_items.iter().chain(orphaned_data_items) {
        for item in items {
            show_item("Would delete ", format!("{} ({}) for {label}", item.path.display(), item.category));
            item.show_files("    ");
        }
    }
    for store in stores {
        let label = format!("Would remove {} from {} for ", store.kind.entry_name(), store.kind.file());
        for key in &store.keys {
            show_item(&label, key.to_string_lossy().into_owned());
        }
    }
}

/// Delete all data items for --all purge. Returns per-item results.
fn delete_all_data_items(
    project_data_items: &[(String, Vec<PurgeItem>)],
    orphaned_data_items: &[(String, Vec<PurgeItem>)],
    interactive: bool,
) -> Vec<PurgeResult> {
    let mut results: Vec<PurgeResult> = Vec::new();
    for (label, items) in project_data_items.iter().chain(orphaned_data_items) {
        for item in items {
            let should_delete = if interactive {
                item.show_files("  ");
                prompt_yes_no(&format!(
                    "Delete {} for {}? [y/N] ",
                    item.category,
                    label
                ))
            } else {
                true
            };
            if !should_delete {
                show_item("Skipped: ", format!("{} for {}", item.path.display(), label));
                results.push(PurgeResult {
                    category: item.category,
                    path: item.path.clone(),
                    deleted: false,
                    error: None,
                });
                continue;
            }
            let result = item.delete();
            results.push(PurgeResult {
                category: item.category,
                path: item.path.clone(),
                deleted: matches!(result, Ok(true)),
                error: result.err().map(|e| e.to_string()),
            });
        }
    }
    results
}

/// Confirm a summary listing for --all purge. Returns true on "y".
fn confirm_all_purge(
    project_data_items: &[(String, Vec<PurgeItem>)],
    orphaned_data_items: &[(String, Vec<PurgeItem>)],
    stores: &[Store],
) -> bool {
    println!("The following items will be deleted for all projects:");
    for (label, items) in project_data_items.iter().chain(orphaned_data_items) {
        show_item("  ", format!("{label}:"));
        for item in items {
            show_item("    - ", format!("{} ({})", item.path.display(), item.category));
            item.show_files("        ");
        }
    }
    for store in stores.iter().filter(|store| !store.keys.is_empty()) {
        let count = store.keys.len();
        println!("  {}: remove {count} project entr{}", store.kind.file(), if count == 1 { "y" } else { "ies" });
        // The projects in ~/.claude.json are already listed above.
        for key in store.keys.iter().filter(|_| store.kind != Kind::ClaudeJson) {
            show_item("    - ", key.to_string_lossy().into_owned());
        }
    }
    prompt_yes_no("Proceed? [y/N] ")
}

/// Load the files with project entries, or exit before anything has been deleted (D-165).
fn load_stores_or_exit(home: &Path) -> [Store; 3] {
    stores::load(home).unwrap_or_else(|e| {
        eprintln!("Error: {e}; nothing was deleted");
        std::process::exit(1);
    })
}

/// Delete a filesystem path (file, dir, or symlink). Returns an error if the
/// path exists and cannot be removed; missing paths are treated as success.
fn delete_path(path: &Path) -> Result<(), String> {
    if path.is_dir() {
        fs::remove_dir_all(path).map_err(|e| {
            format!("failed to remove directory {}: {}", path.display(), e)
        })
    } else if path.exists() || path.symlink_metadata().is_ok() {
        fs::remove_file(path).map_err(|e| {
            format!("failed to remove file {}: {}", path.display(), e)
        })
    } else {
        Ok(()) // nothing to delete
    }
}

/// Print a line the user reads before answering; paths may come from config files (D-180).
fn show_item(label: &str, text: String) {
    println!("{}", prompt_text(label, &text));
}

/// Prompt the user with a y/N question. Returns true only on "y" or "Y".
/// Input typed before the prompt appears is never an answer (D-155); EOF and errors mean no.
fn prompt_yes_no(prompt: &str) -> bool {
    let show = || {
        print!("{}", prompt_text("", prompt));
        io::stdout().flush()
    };
    let mut line = String::new();
    match ask_line(show, &mut line) {
        Ok(_) => line.trim().eq_ignore_ascii_case("y"),
        Err(_) => false,
    }
}

/// Print the purge summary (FR-069-07) and the backup locations (FR-069-11).
fn print_summary(results: &[PurgeResult], backups: &[Backup]) {
    let deleted_count = results.iter().filter(|r| r.deleted).count();
    let total_count = results.len();
    let failed: Vec<&PurgeResult> = results
        .iter()
        .filter(|r| !r.deleted && r.error.is_some())
        .collect();

    println!("\nPurge complete: {deleted_count}/{total_count} item(s) deleted.");
    for backup in backups {
        println!("Backup of {}: {} (still contains the removed project entries)", backup.file, backup.path.display());
    }
    if !backups.is_empty() {
        println!("Delete the backups when you no longer need them; they may contain MCP server secrets.");
    }

    if !failed.is_empty() {
        eprintln!("\nFailures:");
        for f in &failed {
            eprintln!(
                "  - {} ({}): {}",
                f.path.display(),
                f.category,
                f.error.as_ref().unwrap()
            );
        }
    }
}

/// Encode an absolute path as a project directory key (same rule as
/// `oh-my-moda-cli/src/memory.rs::project_key_for` and
/// `oh-my-moda-agent/src/tool/memory.rs::project_key_for`).
fn project_key_for(path: &Path) -> String {
    path.to_string_lossy()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn project_key_for_encodes_workspace_path() {
        assert_eq!(
            project_key_for(Path::new("/home/ubuntu/Workspace/oh-my-moda")),
            "-home-ubuntu-Workspace-oh-my-moda"
        );
    }

    #[test]
    fn project_key_for_encodes_dots_underscores_spaces() {
        assert_eq!(project_key_for(Path::new("/tmp/a.b_c/d e")), "-tmp-a-b-c-d-e");
    }

    #[test]
    fn project_key_for_root() {
        assert_eq!(project_key_for(Path::new("/")), "-");
    }
}
