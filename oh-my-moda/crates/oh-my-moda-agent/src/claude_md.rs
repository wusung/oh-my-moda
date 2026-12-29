//! AGENTS.md hierarchy loading and injection (REQ-008 / FR-008-01..08).
//!
//! Hierarchy (fixed order, pure concatenation, no override semantics):
//!   1. user    — `<home>/.claude/AGENTS.md`
//!   2. project — `<root>/AGENTS.md`
//!   3. project — `<root>/.claude/AGENTS.md`
//!   4. local   — `<root>/AGENTS.local.md`
//!   5. local   — `<root>/.claude/AGENTS.local.md`
//!
//! `<root>` is the nearest ancestor of the cwd that contains a `.git`
//! entry (file or directory; worktrees use a `.git` file). If none is
//! found, `<root>` falls back to the cwd itself.
//!
//! Missing files are skipped silently. Unreadable files (permissions,
//! invalid UTF-8, I/O errors) produce a one-line warning on stderr that
//! never contains the file content, and loading continues with the
//! remaining layers.
//!
//! Safe mode loads no layer (REQ-051 D1); the skipped paths go to the debug log.
//!
//! Each loaded layer is wrapped in a marker pair (FR-008-08):
//!   `<!-- <tag>: <absolute path> -->` ... `<!-- /<tag> -->`
//! where `<tag>` is `user AGENTS.md` / `project AGENTS.md` /
//! `project .claude/AGENTS.md` / `local AGENTS.local.md` /
//! `local .claude/AGENTS.local.md`.
//!
//! Injected content is the raw file content (UTF-8 decoded, byte-for-byte,
//! no truncation, no summarization — NFR-008-03).

use std::path::{Path, PathBuf};

/// One layer of the AGENTS.md hierarchy, in injection order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClaudeMdLayer {
    /// Marker tag, e.g. `user AGENTS.md`. Used in the `<!-- ... -->` markers.
    pub tag: &'static str,
    /// Absolute path of the candidate file.
    pub path: PathBuf,
}

/// The fixed five-layer hierarchy for a given cwd/home pair.
pub fn hierarchy(cwd: &Path, home: &Path) -> Vec<ClaudeMdLayer> {
    let root = find_project_root(cwd);
    vec![
        ClaudeMdLayer { tag: "user AGENTS.md", path: home.join(".claude").join("AGENTS.md") },
        ClaudeMdLayer { tag: "project AGENTS.md", path: root.join("AGENTS.md") },
        ClaudeMdLayer { tag: "project .claude/AGENTS.md", path: root.join(".claude").join("AGENTS.md") },
        ClaudeMdLayer { tag: "local AGENTS.local.md", path: root.join("AGENTS.local.md") },
        ClaudeMdLayer { tag: "local .claude/AGENTS.local.md", path: root.join(".claude").join("AGENTS.local.md") },
    ]
}

/// Find the project root: nearest ancestor of `cwd` containing a `.git`
/// entry (directory for normal repos, file for worktrees/submodules).
/// Falls back to `cwd` when no ancestor has one.
pub fn find_project_root(cwd: &Path) -> PathBuf {
    let start = cwd.canonicalize().unwrap_or_else(|_| cwd.to_path_buf());
    let mut cur = start.as_path();
    loop {
        if cur.join(".git").exists() {
            return cur.to_path_buf();
        }
        match cur.parent() {
            Some(parent) => cur = parent,
            None => return start,
        }
    }
}

/// Render the marker-wrapped block for one loaded layer.
pub fn render_layer(tag: &str, path: &Path, content: &str) -> String {
    format!(
        "<!-- {tag}: {path} -->\n{content}\n<!-- /{tag} -->",
        tag = tag,
        path = path.display(),
        content = content,
    )
}

/// Result of loading the hierarchy.
#[derive(Debug, Default)]
pub struct ClaudeMdInjection {
    /// The concatenated injection block (layers in fixed order, separated by
    /// a blank line), or `None` when no layer was loadable.
    pub block: Option<String>,
    /// One-line warnings for layers that existed but could not be read.
    /// Never contains file content (NFR-008-04).
    pub warnings: Vec<String>,
}

/// Load the hierarchy and build the injection block.
///
/// Missing files are skipped silently. Unreadable files produce exactly
/// one warning line each; the remaining layers are still loaded.
pub fn load_injection(cwd: &Path, home: &Path) -> ClaudeMdInjection {
    load_layers(hierarchy(cwd, home))
}

/// REQ-015 FR-015-04: instruction files of the `--add-dir` directories (used with
/// `--bare`), in flag order. A file reachable by several names (e.g. `CLAUDE.md`
/// symlinked to `AGENTS.md`) is loaded once.
pub fn load_add_dirs(dirs: &[PathBuf]) -> ClaudeMdInjection {
    let mut seen: Vec<PathBuf> = Vec::new();
    let mut layers = Vec::new();
    for dir in dirs {
        for (tag, rel) in [
            ("add-dir CLAUDE.md", "CLAUDE.md"),
            ("add-dir .claude/CLAUDE.md", ".claude/CLAUDE.md"),
            ("add-dir AGENTS.md", "AGENTS.md"),
            ("add-dir .claude/AGENTS.md", ".claude/AGENTS.md"),
        ] {
            let path = dir.join(rel);
            let Ok(canon) = path.canonicalize() else { continue };
            if !seen.contains(&canon) {
                seen.push(canon);
                layers.push(ClaudeMdLayer { tag, path });
            }
        }
    }
    load_layers(layers)
}

fn load_layers(layers: Vec<ClaudeMdLayer>) -> ClaudeMdInjection {
    let mut blocks = Vec::new();
    let mut warnings = Vec::new();
    for layer in layers {
        if !oh_my_moda_config::link_registry::exists(&layer.path) {
            continue;
        }
        if oh_my_moda_config::safe_mode::active() {
            oh_my_moda_config::debug::log("safe-mode", format!("skipped {}: {}", layer.tag, layer.path.display()));
            continue;
        }
        match oh_my_moda_config::link_registry::read_to_string(&layer.path) {
            Ok(content) => blocks.push(render_layer(layer.tag, &layer.path, &content)),
            Err(e) => warnings.push(format!(
                "ommd: warning: cannot read AGENTS.md layer '{}' at {}: {}",
                layer.tag,
                layer.path.display(),
                e
            )),
        }
    }
    ClaudeMdInjection {
        block: if blocks.is_empty() {
            None
        } else {
            Some(blocks.join("\n\n"))
        },
        warnings,
    }
}

#[cfg(test)]
mod tests;
