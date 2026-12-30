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
//! `@path` in a layer imports another file (REQ-312, see `imports`): the layer itself stays
//! verbatim and each imported file follows it in its own `<class> import` block.
//!
//! Rule files (`.claude/rules/**/*.md`, REQ-182, see `rules`) follow the five layers.
//!
//! Injected content is the raw file content (UTF-8 decoded, byte-for-byte,
//! no truncation, no summarization — NFR-008-03).

use oh_my_moda_config::claude_md_excludes::ClaudeMdExcludes;
use oh_my_moda_config::settings::Settings;
use std::path::{Path, PathBuf};

mod imports;
pub(crate) mod rules;

/// One layer of the AGENTS.md hierarchy, in injection order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClaudeMdLayer {
    /// Marker tag, e.g. `user AGENTS.md`. Used in the `<!-- ... -->` markers.
    pub tag: &'static str,
    /// Absolute path of the candidate file.
    pub path: PathBuf,
    /// Files outside this directory need approval to be imported; `None` is unrestricted.
    pub root: Option<PathBuf>,
}

/// The fixed five-layer hierarchy for a given cwd/home pair.
pub fn hierarchy(cwd: &Path, home: &Path) -> Vec<ClaudeMdLayer> {
    let root = find_project_root(cwd);
    let inside = Some(root.clone());
    vec![
        ClaudeMdLayer { tag: "user AGENTS.md", path: home.join(".claude").join("AGENTS.md"), root: None },
        ClaudeMdLayer { tag: "project AGENTS.md", path: root.join("AGENTS.md"), root: inside.clone() },
        ClaudeMdLayer { tag: "project .claude/AGENTS.md", path: root.join(".claude").join("AGENTS.md"), root: inside.clone() },
        ClaudeMdLayer { tag: "local AGENTS.local.md", path: root.join("AGENTS.local.md"), root: inside.clone() },
        ClaudeMdLayer { tag: "local .claude/AGENTS.local.md", path: root.join(".claude").join("AGENTS.local.md"), root: inside },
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

/// One loaded file: a layer or an imported file.
#[derive(Debug, Clone)]
pub struct LoadedFile {
    pub tag: String,
    pub path: PathBuf,
    /// Estimated size.
    pub tokens: u64,
}

impl LoadedFile {
    fn new(tag: &str, path: &Path, content: &str) -> Self {
        Self { tag: tag.to_string(), path: path.to_path_buf(), tokens: crate::history::estimate_tokens(content) }
    }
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
    /// Every loaded file, in injection order.
    pub files: Vec<LoadedFile>,
    /// Rules with `paths`, sent once a matching file is used (REQ-182).
    pub scoped: Vec<rules::ScopedRule>,
}

/// Load the hierarchy and build the injection block, without expanding imports (code review rules).
///
/// Missing files are skipped silently. Unreadable files produce exactly
/// one warning line each; the remaining layers are still loaded.
pub fn load_injection(cwd: &Path, home: &Path) -> ClaudeMdInjection {
    // code_review：不套用 claudeMdExcludes（裁決 11）。
    load_layers(hierarchy(cwd, home), None, None)
}

/// Like [`load_injection`], and expands the `@path` imports of every layer (REQ-312) and loads the rule files (REQ-182).
/// 環境變數 `CLAUDE_CODE_ADDITIONAL_DIRECTORIES_CLAUDE_MD`（後援 `OMMD_ADDITIONAL_DIRECTORIES_CLAUDE_MD`）
/// 只有 `1`、`true` 算開啟（裁決 12）；遵循 `tool/mcp/instructions.rs` 的 `LIMIT_ENV` 寫法。
fn add_dir_claude_md_enabled() -> bool {
    let value = |name: &str| std::env::var(name).ok();
    ["CLAUDE_CODE_ADDITIONAL_DIRECTORIES_CLAUDE_MD", "OMMD_ADDITIONAL_DIRECTORIES_CLAUDE_MD"]
        .iter()
        .find_map(|name| value(name))
        .is_some_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "1" | "true"))
}

/// 把 `--add-dir` 載入的結果併進 `out`（區塊、警告、檔案去重、scoped 規則）。
fn merge_add_dir(out: &mut ClaudeMdInjection, add: ClaudeMdInjection) {
    if let Some(block) = add.block {
        out.block = Some(match &out.block {
            Some(b) => format!("{b}\n\n{block}"),
            None => block,
        });
    }
    out.warnings.extend(add.warnings);
    for f in add.files {
        if !out.files.iter().any(|existing| existing.path == f.path) {
            out.files.push(f);
        }
    }
    out.scoped.extend(add.scoped);
}

pub fn load_with_imports(cwd: &Path, home: &Path, settings: &Settings) -> ClaudeMdInjection {
    let excludes = ClaudeMdExcludes::load();
    let mut importer = imports::Importer::new(settings, cwd, home);
    let mut out = load_layers(hierarchy(cwd, home), Some(&mut importer), Some(&excludes));
    rules::append(&mut out, &mut importer, cwd, home, &excludes);
    // 非 bare 模式、環境變數開啟時：接在專案規則之後載入 --add-dir 目錄（裁決 13）。
    if add_dir_claude_md_enabled() {
        let add = load_add_dirs(
            oh_my_moda_config::add_dir::cli_dirs(),
            cwd,
            settings,
            &mut importer,
            &excludes,
        );
        merge_add_dir(&mut out, add);
    }
    out
}

/// REQ-015 FR-015-04: instruction files of the `--add-dir` directories, in flag order.
/// A file reachable by several names (e.g. `CLAUDE.md` symlinked to `AGENTS.md`) is loaded once.
/// `.claude/rules/**/*.md` 規則也一起掃描：無 `paths` 的載入為指示，帶 `paths` 的僅記錄並略載（裁決 14）。
/// `claudeMdExcludes` 亦適用（裁決 16）。
/// bare 模式：載入 `--add-dir` 目錄的指示檔（不套用 env 閘門，行維持既有；裁決 15）。
/// `claudeMdExcludes` 同樣適用（裁決 16）。
pub(crate) fn load_add_dir_session(cwd: &Path, home: &Path, settings: &Settings) -> ClaudeMdInjection {
    let excludes = ClaudeMdExcludes::load();
    let mut importer = imports::Importer::new(settings, cwd, home);
    load_add_dirs(oh_my_moda_config::add_dir::cli_dirs(), cwd, settings, &mut importer, &excludes)
}

pub fn load_add_dirs(
    dirs: &[PathBuf],
    cwd: &Path,
    settings: &Settings,
    importer: &mut imports::Importer,
    excludes: &ClaudeMdExcludes,
) -> ClaudeMdInjection {
    let mut seen: Vec<PathBuf> = Vec::new();
    let mut layers = Vec::new();
    for dir in dirs {
        let Ok(dir_real) = dir.canonicalize() else { continue };
        for (tag, rel) in [
            ("add-dir CLAUDE.md", "CLAUDE.md"),
            ("add-dir .claude/CLAUDE.md", ".claude/CLAUDE.md"),
            ("add-dir AGENTS.md", "AGENTS.md"),
            ("add-dir .claude/AGENTS.md", ".claude/AGENTS.md"),
            ("add-dir CLAUDE.local.md", "CLAUDE.local.md"),
            ("add-dir AGENTS.local.md", "AGENTS.local.md"),
        ] {
            let path = dir.join(rel);
            let Ok(canon) = path.canonicalize() else { continue };
            if !seen.contains(&canon) {
                seen.push(canon);
                layers.push(ClaudeMdLayer { tag, path, root: Some(dir_real.clone()) });
            }
        }
        for path in rules::add_dir_rule_files(dir, excludes) {
            let Ok(real) = path.canonicalize() else { continue };
            if !seen.contains(&real) {
                seen.push(real);
                layers.push(ClaudeMdLayer {
                    tag: "add-dir rule",
                    path,
                    root: Some(dir_real.clone()),
                });
            }
        }
    }
    load_layers(layers, Some(importer), Some(excludes))
}

fn load_layers(
    layers: Vec<ClaudeMdLayer>,
    mut importer: Option<&mut imports::Importer>,
    excludes: Option<&ClaudeMdExcludes>,
) -> ClaudeMdInjection {
    let mut blocks = Vec::new();
    let mut out = ClaudeMdInjection::default();
    for layer in layers {
        if let Some(excludes) = excludes
            && excludes.excludes(&layer.path, layer.path.canonicalize().ok().as_deref())
        {
            rules::log("excluded", &layer.path);
            continue;
        }
        if !oh_my_moda_config::link_registry::exists(&layer.path) {
            continue;
        }
        if oh_my_moda_config::safe_mode::active() {
            oh_my_moda_config::debug::log("safe-mode", format!("skipped {}: {}", layer.tag, layer.path.display()));
            continue;
        }
        if importer.as_ref().is_some_and(|importer| importer.already_imported(&layer.path)) {
            oh_my_moda_config::debug::log("imports", format!("skipped {}: already imported by an earlier file", layer.path.display()));
            continue;
        }
        match oh_my_moda_config::link_registry::read_to_string(&layer.path) {
            Ok(content) => {
                blocks.push(render_layer(layer.tag, &layer.path, &content));
                out.files.push(LoadedFile::new(layer.tag, &layer.path, &content));
                if let Some(importer) = &mut importer {
                    let class = layer.tag.split(' ').next().unwrap_or_default();
                    let scope = imports::Scope { class, root: layer.root.as_deref() };
                    importer.expand_layer(&layer.path, &content, &scope, &mut out, &mut blocks);
                }
            }
            Err(e) => out.warnings.push(format!(
                "ommd: warning: cannot read AGENTS.md layer '{}' at {}: {}",
                layer.tag,
                layer.path.display(),
                e
            )),
        }
    }
    out.block = (!blocks.is_empty()).then(|| blocks.join("\n\n"));
    out
}

#[cfg(test)]
mod tests;
