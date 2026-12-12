//! CLAUDE.md hierarchy loading and injection (REQ-008 / FR-008-01..08).
//!
//! Hierarchy (fixed order, pure concatenation, no override semantics):
//!   1. user    — `<home>/.claude/CLAUDE.md`
//!   2. project — `<root>/CLAUDE.md`
//!   3. project — `<root>/.claude/CLAUDE.md`
//!   4. local   — `<root>/CLAUDE.local.md`
//!   5. local   — `<root>/.claude/CLAUDE.local.md`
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
//! Each loaded layer is wrapped in a marker pair (FR-008-08):
//!   `<!-- <tag>: <absolute path> -->` ... `<!-- /<tag> -->`
//! where `<tag>` is `user CLAUDE.md` / `project CLAUDE.md` /
//! `project .claude/CLAUDE.md` / `local CLAUDE.local.md` /
//! `local .claude/CLAUDE.local.md`.
//!
//! Injected content is the raw file content (UTF-8 decoded, byte-for-byte,
//! no truncation, no summarization — NFR-008-03).

use std::path::{Path, PathBuf};

/// One layer of the CLAUDE.md hierarchy, in injection order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClaudeMdLayer {
    /// Marker tag, e.g. `user CLAUDE.md`. Used in the `<!-- ... -->` markers.
    pub tag: &'static str,
    /// Absolute path of the candidate file.
    pub path: PathBuf,
}

/// The fixed five-layer hierarchy for a given cwd/home pair.
pub fn hierarchy(cwd: &Path, home: &Path) -> Vec<ClaudeMdLayer> {
    let root = find_project_root(cwd);
    vec![
        ClaudeMdLayer { tag: "user CLAUDE.md", path: home.join(".claude").join("CLAUDE.md") },
        ClaudeMdLayer { tag: "project CLAUDE.md", path: root.join("CLAUDE.md") },
        ClaudeMdLayer { tag: "project .claude/CLAUDE.md", path: root.join(".claude").join("CLAUDE.md") },
        ClaudeMdLayer { tag: "local CLAUDE.local.md", path: root.join("CLAUDE.local.md") },
        ClaudeMdLayer { tag: "local .claude/CLAUDE.local.md", path: root.join(".claude").join("CLAUDE.local.md") },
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
    let mut blocks = Vec::new();
    let mut warnings = Vec::new();
    for layer in hierarchy(cwd, home) {
        if !layer.path.exists() {
            continue;
        }
        match std::fs::read_to_string(&layer.path) {
            Ok(content) => blocks.push(render_layer(layer.tag, &layer.path, &content)),
            Err(e) => warnings.push(format!(
                "ommd: warning: cannot read CLAUDE.md layer '{}' at {}: {}",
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
