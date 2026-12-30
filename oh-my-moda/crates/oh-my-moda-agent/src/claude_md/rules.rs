//! 規則檔 `.claude/rules/**/*.md`（REQ-182）。
//!
//! 沒有 `paths` 的規則與指示檔一起在啟動時送給模型；有 `paths` 的規則先編譯好，
//! 等 Read、Write、Edit 碰到符合的檔案時才由 `loop_::rule_files` 附上。
//! 使用者自己放的連結可以指向任何位置；專案的連結只能指向專案內，或 `trustedExternalRules` 核准的位置。

use super::imports::{Importer, Scope};
use super::{render_layer, ClaudeMdInjection, LoadedFile};
use oh_my_moda_config::claude_md_excludes::ClaudeMdExcludes;
use oh_my_moda_config::path_rules::Globs;
use oh_my_moda_config::trusted_rules::{self, TrustedRules};
use oh_my_moda_config::{debug, env, link_registry, safe_mode};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

mod frontmatter;
mod patterns;

/// 有 `paths` 的規則；內容在會話開始與壓縮之後讀取。
#[derive(Debug, Clone)]
pub struct ScopedRule {
    pub path: PathBuf,
    /// 送給模型的文字：標記、內容，以及它匯入的檔案。
    pub text: String,
    /// `text` 的開頭，內容改變也相同；用來判斷是否已在對話中。
    pub head: String,
    base: PathBuf,
    globs: Globs,
}

impl ScopedRule {
    /// `file` 是工具使用的絕對路徑，`real` 是解析符號連結後的位置。
    /// 從起點外的連結指回來時不算，與 Claude Code 相同。
    pub fn applies(&self, file: &Path, real: Option<&Path>) -> bool {
        let Ok(relative) = file.strip_prefix(&self.base) else { return false };
        let real = real.and_then(|real| real.strip_prefix(&self.base).ok());
        std::iter::once(relative).chain(real).any(|path| self.globs.matches(path))
    }
}

/// 一個規則目錄。
struct Source<'a> {
    /// `user` 或 `project`。
    class: &'static str,
    dir: PathBuf,
    /// `paths` 的起點。
    base: &'a Path,
    /// 連結不得離開的範圍；`None` 為不限。
    inside: Option<&'a Path>,
}

/// 把規則接在指示檔之後：先使用者層，再專案層，各依路徑排序。
pub(super) fn append(
    out: &mut ClaudeMdInjection,
    importer: &mut Importer,
    cwd: &Path,
    home: &Path,
    excludes: &ClaudeMdExcludes,
) {
    let root = super::find_project_root(cwd);
    let user = Source { class: "user", dir: home.join(".claude/rules"), base: cwd, inside: None };
    let project = Source { class: "project", dir: root.join(".claude/rules"), base: &root, inside: Some(&root) };
    let sources = env::lookup_env("OMMD_SETTING_SOURCES");
    for source in [user, project] {
        // 不跟隨連結：它可能指向網路路徑。
        if source.dir.symlink_metadata().is_err() {
            continue;
        }
        if safe_mode::active() {
            debug::log("safe-mode", format!("skipped {} rules: {}", source.class, source.dir.display()));
        } else if sources.as_deref().is_some_and(|list| !list.split(',').any(|name| name.trim() == source.class)) {
            debug::log("rules", format!("skipped {} rules: excluded by --setting-sources", source.class));
        } else {
            load(&source, importer, out, excludes);
        }
    }
}

fn load(
    source: &Source,
    importer: &mut Importer,
    out: &mut ClaudeMdInjection,
    excludes: &ClaudeMdExcludes,
) {
    let mut found = Scan { source, trusted: None, dirs: HashSet::new(), files: Vec::new() };
    found.walk(&source.dir);
    found.files.sort_by(|a, b| a.path.cmp(&b.path));
    let mut blocks: Vec<String> = out.block.take().into_iter().collect();
    let mut scoped = Vec::new();
    for file in found.files {
        // 同一個檔案可能有多個名稱，或已由指示檔匯入。
        if importer.already_loaded(&file.real) {
            log("already-loaded", &file.path);
            continue;
        }
        // 先判斷排除：連結路徑與解析後的路徑任一符合就不載入，不印警告（裁決 9、10）。
        if excludes.excludes(&file.path, Some(&file.real)) {
            log("excluded", &file.path);
            continue;
        }
        let text = match read(&file.real) {
            Ok(text) => text,
            Err(e) => {
                log("unreadable", &file.path);
                out.warnings.push(one_line(&format!("ommd: warning: cannot read rule file {}: {e}", file.path.display())));
                continue;
            }
        };
        let parsed = frontmatter::parse(&text);
        if let Some(e) = &parsed.error {
            log(&format!("frontmatter-error: {e}"), &file.path);
        }
        match patterns::expand(&parsed.paths) {
            // 帶 `paths` 的專案外規則恆不載入（FR-182-08）。
            Some(_) if file.external => log("external-scoped", &file.path),
            Some(patterns) => {
                importer.mark_loaded(&file.real);
                scoped.push((file, parsed.body.to_string(), patterns));
            }
            None => {
                log(if file.external { "external-approved" } else { "launch" }, &file.path);
                let tag = format!("{} rule", source.class);
                blocks.push(render_layer(&tag, &file.path, parsed.body));
                out.files.push(LoadedFile::new(&tag, &file.path, parsed.body));
                importer.expand_layer(&file.path, parsed.body, &scope(source), out, &mut blocks);
            }
        }
    }
    for (file, body, patterns) in scoped {
        let rule = compile(source, file, &body, &patterns, importer, out);
        out.scoped.push(rule);
    }
    out.block = (!blocks.is_empty()).then(|| blocks.join("\n\n"));
}

fn scope<'a>(source: &'a Source) -> Scope<'a> {
    Scope { class: source.class, root: source.inside }
}

/// 匯入的檔案與規則一起送出，不列入啟動時載入的檔案。
fn compile(source: &Source, file: Found, body: &str, patterns: &[String], importer: &Importer, out: &mut ClaudeMdInjection) -> ScopedRule {
    let tag = format!("{} rule", source.class);
    let mut blocks = vec![render_layer(&tag, &file.path, body)];
    let mut imported = ClaudeMdInjection::default();
    importer.separate().expand_layer(&file.path, body, &scope(source), &mut imported, &mut blocks);
    out.warnings.append(&mut imported.warnings);
    let text = crate::system_reminder::wrap(&blocks.join("\n\n"));
    let head = text.split_inclusive('\n').take(2).collect();
    let globs = Globs::new(patterns.iter().map(String::as_str));
    ScopedRule { path: file.path, text, head, base: source.base.to_path_buf(), globs }
}

/// 找到的規則檔。
struct Found {
    path: PathBuf,
    real: PathBuf,
    /// 經核准的專案外檔案。
    external: bool,
}

struct Scan<'a> {
    source: &'a Source<'a>,
    trusted: Option<TrustedRules>,
    /// 走訪過的目錄（解析符號連結後），避免循環。
    dirs: HashSet<PathBuf>,
    files: Vec<Found>,
}

impl Scan<'_> {
    fn walk(&mut self, dir: &Path) {
        let Some((real, _)) = self.locate(dir) else { return };
        if !self.dirs.insert(real) {
            return log("symlink-loop", dir);
        }
        let Ok(entries) = std::fs::read_dir(dir) else { return log("unreadable", dir) };
        for path in entries.flatten().map(|entry| entry.path()) {
            let is_rule = path.extension().is_some_and(|ext| ext == "md");
            let is_link = path.is_symlink();
            // 連結先確認位置，再查種類：不碰網路路徑。
            if is_link || is_rule {
                let Some((real, external)) = self.locate(&path) else { continue };
                if real.is_dir() {
                    self.walk(&path);
                } else if is_rule && real.is_file() {
                    self.files.push(Found { path, real, external });
                }
            } else if path.is_dir() {
                self.walk(&path);
            }
        }
    }

    /// 解析後的位置與是否為核准的專案外路徑；不得載入時為 `None`。
    fn locate(&mut self, path: &Path) -> Option<(PathBuf, bool)> {
        let target = std::fs::read_link(path).ok().and_then(|target| Some(path.parent()?.join(target)));
        let real = if target.as_deref().is_some_and(trusted_rules::is_network) { None } else { path.canonicalize().ok() };
        let Some(real) = real.filter(|real| !trusted_rules::is_network(real)) else {
            log("unreadable", path);
            return None;
        };
        if self.source.inside.is_none_or(|root| real.starts_with(root)) {
            return Some((real, false));
        }
        if self.trusted.get_or_insert_with(trusted_rules::load).allows(&real) {
            return Some((real, true));
        }
        log("external-unapproved", path);
        None
    }
}

fn read(real: &Path) -> Result<String, String> {
    match link_registry::read_to_string(real) {
        Ok(text) => Ok(text),
        Err(e) if e.kind() == std::io::ErrorKind::InvalidData => Err("it is not UTF-8 text".into()),
        Err(e) => Err(e.to_string()),
    }
}

/// 只記路徑與結果，不含內容（NFR-182-03）。
pub(crate) fn log(outcome: &str, path: &Path) {
    debug::log("rules", one_line(&format!("rule loaded ({outcome}): {}", path.display())));
}

fn one_line(text: &str) -> String {
    text.replace(char::is_control, "?")
}

/// 掃描 `dir/.claude/rules/**/*.md`：回傳應載入為指示層的無 `paths` 規則路徑。
/// 帶 `paths` 的規則記錄 `rule loaded (add-dir-scoped)` 並略載（裁決 14）；
/// 被 `claudeMdExcludes` 排除的記錄 `rule loaded (excluded)` 並略載（裁決 16）。
pub(crate) fn add_dir_rule_files(dir: &Path, excludes: &ClaudeMdExcludes) -> Vec<PathBuf> {
    let rules_dir = dir.join(".claude").join("rules");
    let mut out = Vec::new();
    if !rules_dir.is_dir() {
        return out;
    }
    let mut files = Vec::new();
    collect_md(&rules_dir, &mut files);
    files.sort_by(|a, b| a.cmp(b));
    for path in files {
        let Ok(real) = path.canonicalize() else { continue };
        if excludes.excludes(&path, Some(&real)) {
            log("excluded", &path);
            continue;
        }
        let Ok(text) = link_registry::read_to_string(&real) else { continue };
        let parsed = frontmatter::parse(&text);
        if patterns::expand(&parsed.paths).is_some() {
            log("add-dir-scoped", &path);
        } else {
            out.push(path);
        }
    }
    out
}

fn collect_md(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_md(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "md") {
            out.push(path);
        }
    }
}

#[cfg(all(test, unix))]
mod tests;
