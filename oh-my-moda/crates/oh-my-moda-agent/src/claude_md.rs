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
mod tests {
    use super::*;
    use std::fs;

    fn fixture(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "ommd-claudemd-unit-{}-{}-{}",
            tag,
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn root_found_by_git_dir() {
        let base = fixture("root-git");
        let repo = base.join("repo");
        let nested = repo.join("a/b/c");
        fs::create_dir_all(&nested).unwrap();
        fs::create_dir_all(repo.join(".git")).unwrap();
        assert_eq!(find_project_root(&nested), repo.canonicalize().unwrap());
    }

    #[test]
    fn root_found_by_git_file_worktree() {
        let base = fixture("root-wt");
        let repo = base.join("wt");
        let nested = repo.join("sub");
        fs::create_dir_all(&nested).unwrap();
        fs::write(repo.join(".git"), "gitdir: /elsewhere\n").unwrap();
        assert_eq!(find_project_root(&nested), repo.canonicalize().unwrap());
    }

    #[test]
    fn root_falls_back_to_cwd_when_no_git_anywhere() {
        // Build an isolated tree with no .git anywhere in it and no .git in
        // any ancestor we control. If the machine has a .git above the temp
        // dir (unusual), the walk stops there instead — accept either.
        let base = fixture("root-none");
        let nested = base.join("x/y");
        fs::create_dir_all(&nested).unwrap();
        let nested = nested.canonicalize().unwrap();
        let root = find_project_root(&nested);
        let is_self = root == nested;
        let is_ancestor_with_git = nested.starts_with(&root) && root.join(".git").exists();
        assert!(is_self || is_ancestor_with_git, "unexpected root: {root:?}");
    }

    #[test]
    fn missing_files_are_skipped_silently() {
        let base = fixture("missing");
        let home = base.join("home");
        let cwd = base.join("proj");
        fs::create_dir_all(&home).unwrap();
        fs::create_dir_all(&cwd).unwrap();
        let out = load_injection(&cwd, &home);
        assert!(out.block.is_none());
        assert!(out.warnings.is_empty());
    }

    #[test]
    fn order_and_markers_are_stable() {
        let base = fixture("order");
        let home = base.join("home");
        let root = base.join("repo");
        fs::create_dir_all(home.join(".claude")).unwrap();
        fs::create_dir_all(root.join(".claude")).unwrap();
        fs::write(home.join(".claude").join("CLAUDE.md"), "XYZZY-USER-444").unwrap();
        fs::write(root.join("CLAUDE.md"), "XYZZY-PROJECT-111").unwrap();
        fs::write(root.join(".claude").join("CLAUDE.md"), "XYZZY-DOTDIR-222").unwrap();
        fs::write(root.join("CLAUDE.local.md"), "XYZZY-LOCAL-333").unwrap();
        fs::write(root.join(".claude").join("CLAUDE.local.md"), "XYZZY-DOTLOCAL-555").unwrap();
        fs::create_dir_all(root.join(".git")).unwrap();

        let out = load_injection(&root, &home);
        let block = out.block.expect("block expected");
        assert!(out.warnings.is_empty());
        let pos = |m: &str| block.find(m).unwrap_or_else(|| panic!("missing {m} in:\n{block}"));
        assert!(pos("XYZZY-USER-444") < pos("XYZZY-PROJECT-111"));
        assert!(pos("XYZZY-PROJECT-111") < pos("XYZZY-DOTDIR-222"));
        assert!(pos("XYZZY-DOTDIR-222") < pos("XYZZY-LOCAL-333"));
        assert!(pos("XYZZY-LOCAL-333") < pos("XYZZY-DOTLOCAL-555"));
        // Markers wrap each layer with absolute paths.
        assert!(block.contains(&format!("<!-- user CLAUDE.md: {} -->", home.join(".claude").join("CLAUDE.md").canonicalize().unwrap_or_else(|_| home.join(".claude").join("CLAUDE.md")).display())));
        assert!(block.contains("<!-- /user CLAUDE.md -->"));
        assert!(block.contains("<!-- /local .claude/CLAUDE.local.md -->"));
    }

    #[test]
    fn unreadable_layer_warns_and_others_still_load() {
        let base = fixture("unreadable");
        let home = base.join("home");
        let root = base.join("repo");
        fs::create_dir_all(home.join(".claude")).unwrap();
        // A directory where a file is expected is unreadable as a file on
        // every platform and every uid (chmod 000 is a no-op for root).
        fs::create_dir_all(home.join(".claude").join("CLAUDE.md")).unwrap();
        fs::create_dir_all(root.join(".claude")).unwrap();
        fs::write(root.join("CLAUDE.md"), "XYZZY-PROJECT-111").unwrap();
        fs::create_dir_all(root.join(".git")).unwrap();

        let out = load_injection(&root, &home);
        assert_eq!(out.warnings.len(), 1, "expected exactly one warning: {:?}", out.warnings);
        assert!(out.warnings[0].contains("user CLAUDE.md"));
        assert!(!out.warnings[0].contains("XYZZY"), "warning must not leak file content");
        let block = out.block.expect("project layer must still load");
        assert!(block.contains("XYZZY-PROJECT-111"));
        assert!(!block.contains("XYZZY-USER-444"));
    }

    #[test]
    fn content_is_injected_byte_for_byte() {
        let base = fixture("byte");
        let home = base.join("home");
        let root = base.join("repo");
        fs::create_dir_all(&home).unwrap();
        fs::create_dir_all(root.join(".git")).unwrap();
        let raw = "line1\n\n  indented  \ntrailing no newline";
        fs::write(root.join("CLAUDE.md"), raw).unwrap();
        let out = load_injection(&root, &home);
        let block = out.block.unwrap();
        assert!(block.contains(raw), "content must be injected verbatim");
    }

    #[test]
    fn load_stays_well_under_100ms() {
        let base = fixture("perf");
        let home = base.join("home");
        let root = base.join("repo");
        fs::create_dir_all(home.join(".claude")).unwrap();
        fs::create_dir_all(root.join(".claude")).unwrap();
        for i in 0..5 {
            let p = match i {
                0 => home.join(".claude").join("CLAUDE.md"),
                1 => root.join("CLAUDE.md"),
                2 => root.join(".claude").join("CLAUDE.md"),
                3 => root.join("CLAUDE.local.md"),
                _ => root.join(".claude").join("CLAUDE.local.md"),
            };
            fs::write(p, "x".repeat(4096)).unwrap();
        }
        fs::create_dir_all(root.join(".git")).unwrap();
        let start = std::time::Instant::now();
        let out = load_injection(&root, &home);
        let elapsed = start.elapsed();
        assert!(out.block.is_some());
        assert!(elapsed.as_millis() < 100, "load took {:?}", elapsed);
    }
}
