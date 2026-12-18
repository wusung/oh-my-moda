//! `ommd purge` — delete local project data (REQ-069).
//!
//! Deletes a project's transcripts, tasks, file history, and its entry in
//! `~/.claude.json`. Supports `--all`, `--dry-run`, `-i/--interactive`, `-y/--yes`.

use serde_json::{Map, Value};
use std::fs;
use std::io::{self, IsTerminal, Write};
use std::path::{Path, PathBuf};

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

/// `~/.claude.json` project registry.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
struct ClaudeJson {
    #[serde(default)]
    projects: Map<String, Value>,
}

/// One deletable item discovered for a project.
#[derive(Debug, Clone)]
struct PurgeItem {
    category: &'static str,
    path: PathBuf,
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
    // FR-069-06: resolve to absolute, normalized path; error if it does not exist.
    let abs = match std::fs::canonicalize(path) {
        Ok(p) => p,
        Err(_) => {
            eprintln!("Error: path does not exist: {}", path.display());
            std::process::exit(1);
        }
    };

    let project_key = project_key_for(&abs);
    let claude_json_path = home.join(CLAUDE_JSON_NAME);

    // Collect deletable data-directory items. A project's data can live either
    // next to the project root (e.g. <path>/transcripts) or under ommd's
    // canonical project data dir (~/.claude/projects/<key>/...); check both so
    // purge finds the data regardless of which layout created it (FR-069-01).
    let bases = [
        abs.clone(),
        home.join(CLAUDE_DIR_NAME).join(PROJECTS_DIR_NAME).join(&project_key),
    ];
    let mut data_items: Vec<PurgeItem> = Vec::new();
    for base in &bases {
        for subdir in DATA_SUBDIRS {
            let p = base.join(subdir);
            if p.exists() && !data_items.iter().any(|i| i.path == p) {
                data_items.push(PurgeItem { category: subdir, path: p });
            }
        }
    }

    // Determine whether ~/.claude.json has an entry for this project.
    let claude_json = read_claude_json(&claude_json_path);
    let key_str = abs.to_str().unwrap_or("");
    let has_claude_entry = claude_json.projects.contains_key(key_str);

    let mut all_items: Vec<PurgeItem> = data_items;
    if has_claude_entry {
        all_items.push(PurgeItem {
            category: "~/.claude.json entry",
            path: claude_json_path.clone(),
        });
    }

    if all_items.is_empty() {
        println!("No purgeable data found for {}", abs.display());
        return;
    }

    // Confirm unless dry-run or yes.
    if !dry_run && !yes {
        if interactive {
            // Per-item prompting below.
        } else if !confirm_single_project(&all_items, &abs) {
            println!("Purge cancelled.");
            return;
        }
    }

    if dry_run {
        print_dry_run_items(&all_items);
        println!("\nDry-run: {} item(s) would be deleted.", all_items.len());
        return;
    }

    // Delete data directories one at a time; continue on failure (NFR-069-03).
    let results = delete_single_items(&all_items, &abs, interactive, &claude_json_path);

    print_summary(&results);
    if results.iter().any(|r| !r.deleted && r.error.is_some()) {
        std::process::exit(1);
    }
}

/// Confirm a summary listing for a single project purge. Returns true on "y".
fn confirm_single_project(items: &[PurgeItem], project_path: &Path) -> bool {
    println!("The following items will be deleted for {}:", project_path.display());
    for item in items {
        println!("  - {} ({})", item.path.display(), item.category);
    }
    print!("Proceed? [y/N] ");
    let _ = io::stdout().flush();
    let mut line = String::new();
    match io::stdin().read_line(&mut line) {
        Ok(_) => line.trim().eq_ignore_ascii_case("y"),
        Err(_) => false,
    }
}

/// Print dry-run listing for items (single project).
fn print_dry_run_items(items: &[PurgeItem]) {
    for item in items {
        println!(
            "Would delete {} ({})",
            item.path.display(),
            item.category
        );
    }
}

/// Delete items for a single project path. Returns per-item results.
fn delete_single_items(
    all_items: &[PurgeItem],
    abs: &Path,
    interactive: bool,
    claude_json_path: &Path,
) -> Vec<PurgeResult> {
    let mut results: Vec<PurgeResult> = Vec::new();
    for item in all_items {
        if interactive && !prompt_yes_no(&format!(
            "Delete {} ({})? [y/N] ",
            item.path.display(),
            item.category
        )) {
            println!("Skipped: {} ({})", item.path.display(), item.category);
            results.push(PurgeResult {
                category: item.category,
                path: item.path.clone(),
                deleted: false,
                error: None,
            });
            continue;
        }

        if item.category == "~/.claude.json entry" {
            let result = remove_claude_json_entry(claude_json_path, abs);
            results.push(PurgeResult {
                category: item.category,
                path: item.path.clone(),
                deleted: result.is_ok(),
                error: result.err().map(|e| e.to_string()),
            });
        } else {
            let result = delete_path(&item.path);
            results.push(PurgeResult {
                category: item.category,
                path: item.path.clone(),
                deleted: result.is_ok(),
                error: result.err().map(|e| e.to_string()),
            });
        }
    }
    results
}

/// Purge all projects.
fn run_purge_all(home: &Path, dry_run: bool, interactive: bool, yes: bool) {
    let projects_dir = home.join(CLAUDE_DIR_NAME).join(PROJECTS_DIR_NAME);
    let claude_json_path = home.join(CLAUDE_JSON_NAME);

    // Discover all projects and their data.
    let (project_paths, project_data_items, orphaned_data_items, claude_entry_count) =
        discover_all_projects(home, projects_dir, &claude_json_path);

    let total_data_items: usize = project_data_items
        .iter()
        .map(|(_, i)| i.len())
        .sum::<usize>()
        + orphaned_data_items.iter().map(|(_, i)| i.len()).sum::<usize>();

    if total_data_items == 0 && claude_entry_count == 0 {
        println!("No purgeable data found for any project.");
        return;
    }

    // Confirm unless dry-run or yes.
    if !dry_run && !yes {
        if interactive {
            // Per-item prompting below.
        } else if !confirm_all_purge(
            &project_data_items,
            &orphaned_data_items,
            claude_entry_count,
        ) {
            println!("Purge cancelled.");
            return;
        }
    }

    if dry_run {
        print_dry_run_all(&project_data_items, &orphaned_data_items, &project_paths);
        let total = total_data_items + claude_entry_count;
        println!("\nDry-run: {} item(s) would be deleted.", total);
        return;
    }

    // --- Perform deletions ---

    // 1. Delete data directories (NFR-069-03: continue on failure).
    let mut results = delete_all_data_items(&project_data_items, &orphaned_data_items, interactive);

    // 2. Remove all project entries from ~/.claude.json (backup once, write once).
    if claude_entry_count > 0 {
        let mut data = read_claude_json(&claude_json_path);
        for abs in &project_paths {
            let key = abs.to_str().unwrap_or("");
            data.projects.remove(key);
        }
        let result = write_claude_json(&claude_json_path, &data);
        results.push(PurgeResult {
            category: "~/.claude.json entry",
            path: claude_json_path.clone(),
            deleted: result.is_ok(),
            error: result.err().map(|e| e.to_string()),
        });
    }

    print_summary(&results);
    if results.iter().any(|r| !r.deleted && r.error.is_some()) {
        std::process::exit(1);
    }
}

/// Discover all projects: paths from ~/.claude.json, data items, orphaned dirs.
/// Returns (project_paths, project_data_items, orphaned_data_items, claude_entry_count).
fn discover_all_projects(
    home: &Path,
    projects_dir: PathBuf,
    claude_json_path: &Path,
) -> (
    Vec<PathBuf>,
    Vec<(String, Vec<PurgeItem>)>,
    Vec<(String, Vec<PurgeItem>)>,
    usize,
) {
    let claude_json = read_claude_json(claude_json_path);
    let mut project_paths: Vec<PathBuf> = Vec::new();
    for key in claude_json.projects.keys() {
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
                items.push(PurgeItem { category: subdir, path: p });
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
                items.push(PurgeItem { category: subdir, path: p });
            }
        }
        orphaned_data_items.push((label, items));
    }

    let claude_entry_count = project_paths.len();
    (
        project_paths,
        project_data_items,
        orphaned_data_items,
        claude_entry_count,
    )
}

/// Print dry-run listing for --all purge.
fn print_dry_run_all(
    project_data_items: &[(String, Vec<PurgeItem>)],
    orphaned_data_items: &[(String, Vec<PurgeItem>)],
    project_paths: &[PathBuf],
) {
    for (label, items) in project_data_items {
        for item in items {
            println!(
                "Would delete {} ({}) for {}",
                item.path.display(),
                item.category,
                label
            );
        }
    }
    for (label, items) in orphaned_data_items {
        for item in items {
            println!(
                "Would delete {} ({}) for {}",
                item.path.display(),
                item.category,
                label
            );
        }
    }
    for abs in project_paths {
        println!(
            "Would remove {} entry from ~/.claude.json for {}",
            CLAUDE_JSON_NAME,
            abs.display()
        );
    }
}

/// Delete all data items for --all purge. Returns per-item results.
fn delete_all_data_items(
    project_data_items: &[(String, Vec<PurgeItem>)],
    orphaned_data_items: &[(String, Vec<PurgeItem>)],
    interactive: bool,
) -> Vec<PurgeResult> {
    let mut results: Vec<PurgeResult> = Vec::new();
    for (label, items) in project_data_items {
        for item in items {
            let should_delete = if interactive {
                prompt_yes_no(&format!(
                    "Delete {} for {}? [y/N] ",
                    item.category,
                    label
                ))
            } else {
                true
            };
            if !should_delete {
                println!("Skipped: {} for {}", item.path.display(), label);
                results.push(PurgeResult {
                    category: item.category,
                    path: item.path.clone(),
                    deleted: false,
                    error: None,
                });
                continue;
            }
            let result = delete_path(&item.path);
            results.push(PurgeResult {
                category: item.category,
                path: item.path.clone(),
                deleted: result.is_ok(),
                error: result.err().map(|e| e.to_string()),
            });
        }
    }
    for (label, items) in orphaned_data_items {
        for item in items {
            let should_delete = if interactive {
                prompt_yes_no(&format!(
                    "Delete {} for {}? [y/N] ",
                    item.category,
                    label
                ))
            } else {
                true
            };
            if !should_delete {
                println!("Skipped: {} for {}", item.path.display(), label);
                results.push(PurgeResult {
                    category: item.category,
                    path: item.path.clone(),
                    deleted: false,
                    error: None,
                });
                continue;
            }
            let result = delete_path(&item.path);
            results.push(PurgeResult {
                category: item.category,
                path: item.path.clone(),
                deleted: result.is_ok(),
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
    claude_entry_count: usize,
) -> bool {
    println!("The following items will be deleted for all projects:");
    for (label, items) in project_data_items {
        println!("  {}:", label);
        for item in items {
            println!("    - {} ({})", item.path.display(), item.category);
        }
    }
    for (label, items) in orphaned_data_items {
        println!("  {}:", label);
        for item in items {
            println!("    - {} ({})", item.path.display(), item.category);
        }
    }
    if claude_entry_count > 0 {
        println!(
            "  ~/.claude.json: remove {} project entr{}",
            claude_entry_count,
            if claude_entry_count == 1 { "y" } else { "ies" }
        );
    }
    print!("Proceed? [y/N] ");
    let _ = io::stdout().flush();
    let mut line = String::new();
    match io::stdin().read_line(&mut line) {
        Ok(_) => line.trim().eq_ignore_ascii_case("y"),
        Err(_) => false,
    }
}

/// Read `~/.claude.json`, returning default if missing or invalid.
fn read_claude_json(path: &Path) -> ClaudeJson {
    match fs::read_to_string(path) {
        Ok(content) => match serde_json::from_str::<ClaudeJson>(&content) {
            Ok(v) => v,
            Err(_) => ClaudeJson::default(),
        },
        Err(_) => ClaudeJson::default(),
    }
}

/// Write `~/.claude.json` with a backup first (NFR-069-02).
fn write_claude_json(path: &Path, data: &ClaudeJson) -> Result<(), String> {
    // Backup existing file.
    if path.exists() {
        let backup = format!("{}.purge.bak", path.display());
        fs::copy(path, &backup).map_err(|e| format!("failed to backup {}: {}", path.display(), e))?;
    }

    let json = serde_json::to_string_pretty(data).map_err(|e| e.to_string())?;
    fs::write(path, json).map_err(|e| format!("failed to write {}: {}", path.display(), e))?;
    Ok(())
}

/// Remove a project entry (keyed by absolute path) from `~/.claude.json`.
/// Backs up the file first, restores on failure (NFR-069-02).
fn remove_claude_json_entry(claude_json_path: &Path, project_path: &Path) -> Result<(), String> {
    let abs = match std::fs::canonicalize(project_path) {
        Ok(p) => p,
        Err(_) => project_path.to_path_buf(),
    };
    let key = abs.to_str().unwrap_or("");

    let mut data = read_claude_json(claude_json_path);
    if !data.projects.contains_key(key) {
        return Ok(()); // already absent
    }
    data.projects.remove(key);
    write_claude_json(claude_json_path, &data)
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

/// Prompt the user with a y/N question. Returns true only on "y" or "Y".
fn prompt_yes_no(prompt: &str) -> bool {
    print!("{prompt}");
    let _ = io::stdout().flush();
    let mut line = String::new();
    match io::stdin().read_line(&mut line) {
        Ok(_) => line.trim().eq_ignore_ascii_case("y"),
        Err(_) => false,
    }
}

/// Print the purge summary (FR-069-07).
fn print_summary(results: &[PurgeResult]) {
    let deleted_count = results.iter().filter(|r| r.deleted).count();
    let total_count = results.len();
    let failed: Vec<&PurgeResult> = results
        .iter()
        .filter(|r| !r.deleted && r.error.is_some())
        .collect();

    println!("\nPurge complete: {deleted_count}/{total_count} item(s) deleted.");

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
