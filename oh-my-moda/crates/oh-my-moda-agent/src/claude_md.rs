//! AGENTS.md hierarchy loading and injection (REQ-008 / FR-008-01..08).
//!
//! Hierarchy (fixed order, pure concatenation, no override semantics):
//!   0. managed — managed settings 的 `claudeMd`（組織層級，只讀 managed 來源，不經 `claudeMdExcludes`、`--setting-sources` 不影響）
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
    let mut out = ClaudeMdInjection::default();
    load_layers(hierarchy(cwd, home), None, None, &mut out);
    out
}

/// Like [`load_injection`], and expands the `@path` imports of every layer (REQ-312) and loads the rule files (REQ-182).
pub fn load_with_imports(cwd: &Path, home: &Path, settings: &Settings) -> ClaudeMdInjection {
    let excludes = ClaudeMdExcludes::load();
    let mut importer = imports::Importer::new(settings, cwd, home);
    let mut out = ClaudeMdInjection::default();

    // A. managed claudeMd 放在最前面（不經 ClaudeMdExcludes、`--setting-sources` 不影響；
    //    `--safe-mode` 不載入並寫 debug log；`--bare` 走 `load_add_dirs`，本來就不會載入）。
    // 與 `claude_md_load::load_session_with_scope` 的 ManagedOnly 範圍共用此函式。
    let (block, file) = load_managed_claude_md();
    if let Some(b) = block {
        out.block = Some(b);
    }
    if let Some(f) = file {
        out.files.push(f);
    }

    load_layers(hierarchy(cwd, home), Some(&mut importer), Some(&excludes), &mut out);
    rules::append(&mut out, &mut importer, cwd, home, &excludes);
    if add_dirs_enabled() {
        append_add_dirs(oh_my_moda_config::add_dir::cli_dirs(), true, &mut importer, &excludes, &mut out);
    }
    out
}

/// 載入 managed claudeMd 為 block 與 LoadedFile（`load_with_imports` 與
/// `claude_md_load::load_session_with_scope` 的 ManagedOnly 範圍共用）。
/// `--safe-mode` 時不載入並寫 debug log；沒有 managed 檔案時兩者皆為 None。
pub(crate) fn load_managed_claude_md() -> (Option<String>, Option<LoadedFile>) {
    if let Some((path, text)) = oh_my_moda_config::managed_claude_md::load() {
        if oh_my_moda_config::safe_mode::active() {
            oh_my_moda_config::debug::log("safe-mode", format!("skipped managed claudeMd: {}", path.display()));
            (None, None)
        } else {
            let file = LoadedFile::new("managed claudeMd", &path, &text);
            (Some(render_layer("managed claudeMd", &path, &text)), Some(file))
        }
    } else {
        (None, None)
    }
}

/// `--add-dir` 目錄的指示檔，依載入順序。`*.local.md` 只在 [`ADD_DIR_ENV`] 開啟時載入。
const ADD_DIR_FILES: [(&str, &str); 6] = [
    ("add-dir CLAUDE.md", "CLAUDE.md"),
    ("add-dir .claude/CLAUDE.md", ".claude/CLAUDE.md"),
    ("add-dir AGENTS.md", "AGENTS.md"),
    ("add-dir .claude/AGENTS.md", ".claude/AGENTS.md"),
    ("add-dir CLAUDE.local.md", "CLAUDE.local.md"),
    ("add-dir AGENTS.local.md", "AGENTS.local.md"),
];

/// 一般模式也載入 `--add-dir` 目錄的指示檔與規則（REQ-182 FR-182-10）；ommd 的名稱優先（REQ-184）。
const ADD_DIR_ENV: [&str; 2] = ["OMMD_ADDITIONAL_DIRECTORIES_CLAUDE_MD", "CLAUDE_CODE_ADDITIONAL_DIRECTORIES_CLAUDE_MD"];

fn add_dirs_enabled() -> bool {
    let value = ADD_DIR_ENV.iter().find_map(|name| oh_my_moda_config::env::lookup_env(name));
    crate::unchecked_action::is_truthy(value.as_deref())
}

/// REQ-015 FR-015-04: instruction files of the `--add-dir` directories with `--bare`, in flag order.
/// Imports are expanded; files outside the added directory need approval.
pub fn load_add_dirs(dirs: &[PathBuf], cwd: &Path, home: &Path, settings: &Settings) -> ClaudeMdInjection {
    let mut out = ClaudeMdInjection::default();
    append_add_dirs(dirs, false, &mut imports::Importer::new(settings, cwd, home), &ClaudeMdExcludes::load(), &mut out);
    out
}

/// `everything`：另外載入 `*.local.md` 與規則檔。
fn append_add_dirs(dirs: &[PathBuf], everything: bool, importer: &mut imports::Importer, excludes: &ClaudeMdExcludes, out: &mut ClaudeMdInjection) {
    let mut seen: Vec<PathBuf> = Vec::new();
    for dir in dirs {
        let mut layers = Vec::new();
        for (tag, rel) in ADD_DIR_FILES.into_iter().filter(|(_, rel)| everything || !rel.ends_with(".local.md")) {
            let path = dir.join(rel);
            let Ok(canon) = path.canonicalize() else { continue };
            // 同一個檔案可能有多個名稱（例如 `CLAUDE.md` 連到 `AGENTS.md`），或就是專案的指示檔。
            if !seen.contains(&canon) && !importer.already_loaded(&canon) {
                seen.push(canon);
                layers.push(ClaudeMdLayer { tag, path, root: dir.canonicalize().ok() });
            }
        }
        load_layers(layers, Some(importer), Some(excludes), out);
        if everything {
            rules::append_add_dir(out, importer, dir, excludes);
        }
    }
}

/// 把 `layers` 接在 `out` 之後。`excludes` 為 `None` 時不套用 `claudeMdExcludes`。
fn load_layers(layers: Vec<ClaudeMdLayer>, mut importer: Option<&mut imports::Importer>, excludes: Option<&ClaudeMdExcludes>, out: &mut ClaudeMdInjection) {
    let mut blocks: Vec<String> = out.block.take().into_iter().collect();
    for layer in layers {
        if !oh_my_moda_config::link_registry::exists(&layer.path) {
            continue;
        }
        if excludes.is_some_and(|excludes| excludes.excludes(&layer.path, layer.path.canonicalize().ok().as_deref())) {
            rules::log("excluded", &layer.path);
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
                    importer.expand_layer(&layer.path, &content, &scope, out, &mut blocks);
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
}

#[cfg(test)]
mod tests;
