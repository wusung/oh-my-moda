//! Plugin loading (REQ-044 FR-044-01..04, REQ-045 FR-045-01..04).
//!
//! Minimal viable design, aligned with the existing skill architecture:
//! a **plugin** is a bundle of one or more skills. A *plugin root* is either
//!
//!   1. a directory, or
//!   2. a `.zip` archive (extracted to a temporary directory at load time),
//!
//! whose layout is one of:
//!
//!   * `<root>/SKILL.md`                — single-plugin root, or
//!   * `<root>/<plugin-name>/SKILL.md`  — bundle of plugins (direct children only)
//!
//! Each plugin is a skill directory exactly as understood by
//! `skills::load_skill_from_dir` (SKILL.md + optional executable script).
//! Loading a plugin = discovering its skill(s), making them findable through
//! the normal skill search path, and registering them as loaded in this
//! session (`SkillManager::register_loaded_skill`).
//!
//! Deliberately out of scope (minimal viable design, see QA report):
//!   * dynamic-library/native plugins (no `libloading`, no ABI concerns)
//!   * inter-plugin dependencies (each plugin is self-contained)
//!   * multiple `--plugin-dir` flags (single path per invocation)
//!   * versioning / conflict resolution (first-loaded name wins for the
//!     session registry; on-disk discovery order is sorted)

use crate::agent::Agent;
use crate::skills::{self, SkillDefinition};
use std::path::{Component, Path, PathBuf};

/// Result of discovering the plugins inside a plugin root.
///
/// Holds on to the temporary extraction directory (when loading from a .zip)
/// so the extracted files outlive plugin execution; dropped when the owning
/// `Agent` is dropped.
pub struct LoadedPluginSet {
    /// Skills discovered in the plugin root (sorted by path for determinism).
    pub skills: Vec<SkillDefinition>,
    _tempdir: Option<tempfile::TempDir>,
}

impl Clone for LoadedPluginSet {
    fn clone(&self) -> Self {
        LoadedPluginSet {
            skills: self.skills.clone(),
            _tempdir: None, // Don't preserve tempdir for clones used in temporary agents
        }
    }
}

const SKILL_MD: &str = "SKILL.md";

fn is_zip_path(path: &Path) -> bool {
    path.extension().map(|e| e.eq_ignore_ascii_case("zip")).unwrap_or(false)
}

/// Reject archive entries whose name could escape the extraction directory.
fn safe_enclosed_name(name: &str) -> Option<PathBuf> {
    let p = Path::new(name);
    if p.is_absolute() {
        return None;
    }
    let mut out = PathBuf::new();
    for c in p.components() {
        match c {
            Component::Normal(part) => out.push(part),
            Component::CurDir => {}
            _ => return None, // ParentDir / Prefix / RootDir
        }
    }
    if out.as_os_str().is_empty() { None } else { Some(out) }
}

fn extract_zip(zip_path: &Path) -> anyhow::Result<(tempfile::TempDir, PathBuf)> {
    let file = std::fs::File::open(zip_path)
        .map_err(|e| anyhow::anyhow!("cannot open zip file {}: {e}", zip_path.display()))?;
    let mut archive = zip::ZipArchive::new(file)
        .map_err(|e| anyhow::anyhow!("cannot read zip archive {}: {e}", zip_path.display()))?;
    let tmp = tempfile::tempdir().map_err(|e| anyhow::anyhow!("cannot create temp dir: {e}"))?;
    let dest = tmp.path().to_path_buf();
    for i in 0..archive.len() {
        let entry = archive
            .by_index(i)
            .map_err(|e| anyhow::anyhow!("cannot read zip entry #{i} in {}: {e}", zip_path.display()))?;
        // zip 9：ZipFile::name() 回傳 Result<Cow<str>>；名稱無法解碼的項目與逃出目錄的項目一樣略過。
        let Ok(name) = entry.name() else {
            continue;
        };
        let Some(rel) = safe_enclosed_name(&name) else {
            // Skip entries that would escape the extraction directory.
            continue;
        };
        let out_path = dest.join(&rel);
        if entry.is_dir() {
            std::fs::create_dir_all(&out_path)
                .map_err(|e| anyhow::anyhow!("cannot create {}: {e}", out_path.display()))?;
            continue;
        }
        if let Some(parent) = out_path.parent().map(Path::to_path_buf) {
            std::fs::create_dir_all(&parent)
                .map_err(|e| anyhow::anyhow!("cannot create {}: {e}", parent.display()))?;
        }
        let mut out = std::fs::File::create(&out_path)
            .map_err(|e| anyhow::anyhow!("cannot write {}: {e}", out_path.display()))?;
        let mut reader = entry;
        std::io::copy(&mut reader, &mut out)
            .map_err(|e| anyhow::anyhow!("cannot extract {}: {e}", rel.display()))?;
    }
    Ok((tmp, dest))
}

/// Collect the plugin root to scan: either the directory itself or a fresh
/// extraction of the zip. Returns the scan root and the tempdir guard (if any).
fn resolve_root(path: &Path) -> anyhow::Result<(PathBuf, Option<tempfile::TempDir>)> {
    if path.is_dir() {
        return Ok((path.to_path_buf(), None));
    }
    if path.is_file() && is_zip_path(path) {
        let (tmp, dest) = extract_zip(path)?;
        return Ok((dest, Some(tmp)));
    }
    if path.is_file() {
        anyhow::bail!("plugin path {} is a file but not a .zip archive", path.display());
    }
    anyhow::bail!("plugin path does not exist: {}", path.display());
}

/// Largest plugin archive accepted over the network (NFR-045-03).
const MAX_PLUGIN_URL_BYTES: u64 = 50 * 1024 * 1024; // 50 MiB

/// Download a plugin .zip from `url` into a temporary file (REQ-045,
/// FR-045-02).
///
/// Only `http`/`https` URLs are accepted. The response is size-capped and
/// time-bounded (NFR-045-01/02/03). The returned temp file has a `.zip`
/// suffix so it can be fed to the same discovery path as `--plugin-dir`.
/// The caller owns the temp file; deleting it (drop) removes it from disk.
/// Note: this only downloads and type-checks nothing — pass the result to
/// `validate_plugin_dir` / `Agent::load_plugin_dir` to verify contents.
pub async fn download_plugin_url(url: &str) -> anyhow::Result<tempfile::NamedTempFile> {
    use std::io::Write;

    let parsed = reqwest::Url::parse(url)
        .map_err(|e| anyhow::anyhow!("invalid URL '{url}': {e}"))?;
    match parsed.scheme() {
        "http" | "https" => {}
        scheme => anyhow::bail!(
            "unsupported URL scheme '{scheme}' in --plugin-url (expected http or https)"
        ),
    }

    let client = oh_my_moda_model::tls::client_builder()
        .timeout(std::time::Duration::from_secs(30))
        .build()
        .map_err(|e| anyhow::anyhow!("cannot build HTTP client: {e}"))?;
    let response = client
        .get(parsed)
        .send()
        .await
        .map_err(|e| anyhow::anyhow!("failed to download plugin from '{url}': {e}"))?;
    let status = response.status();
    if !status.is_success() {
        anyhow::bail!("failed to download plugin from '{url}': HTTP {status}");
    }
    if let Some(len) = response.content_length() {
        if len > MAX_PLUGIN_URL_BYTES {
            anyhow::bail!(
                "plugin archive from '{url}' is too large ({len} bytes, max {MAX_PLUGIN_URL_BYTES} bytes)"
            );
        }
    }
    let bytes = response
        .bytes()
        .await
        .map_err(|e| anyhow::anyhow!("failed to read response body from '{url}': {e}"))?;
    if bytes.len() as u64 > MAX_PLUGIN_URL_BYTES {
        anyhow::bail!(
            "plugin archive from '{url}' is too large ({} bytes, max {MAX_PLUGIN_URL_BYTES} bytes)",
            bytes.len()
        );
    }

    let mut tmp = tempfile::Builder::new()
        .suffix(".zip")
        .tempfile()
        .map_err(|e| anyhow::anyhow!("cannot create temporary file for plugin download: {e}"))?;
    tmp.write_all(&bytes)
        .and_then(|()| tmp.flush())
        .map_err(|e| anyhow::anyhow!("cannot write downloaded plugin to temp file: {e}"))?;
    Ok(tmp)
}

fn find_plugin_dirs(root: &Path) -> anyhow::Result<Vec<PathBuf>> {
    // Layout 1: the root itself is a single plugin.
    if root.join(SKILL_MD).is_file() {
        return Ok(vec![root.to_path_buf()]);
    }
    // Layout 2: direct children of the root, each a plugin.
    let mut dirs = Vec::new();
    for entry in std::fs::read_dir(root)
        .map_err(|e| anyhow::anyhow!("cannot read plugin directory {}: {e}", root.display()))?
    {
        let entry = entry.map_err(|e| anyhow::anyhow!("cannot read directory entry: {e}"))?;
        let ptype = entry
            .file_type()
            .map_err(|e| anyhow::anyhow!("cannot stat {}: {e}", entry.path().display()))?;
        let candidate = entry.path();
        // Nested .zip files inside a bundle are not supported (documented).
        if ptype.is_dir() && candidate.join(SKILL_MD).is_file() {
            dirs.push(candidate);
        }
    }
    dirs.sort();
    Ok(dirs)
}

/// Discover and fully validate the plugins under `path`.
///
/// Returns the parsed skills plus the tempdir guard (if the plugins came from
/// a zip extraction). The caller owns the guard and must keep it alive as
/// long as the skills are used.
// Verified: discover function is public (pub) to ensure plugin command builds correctly
pub fn discover(path: &Path) -> anyhow::Result<(Vec<SkillDefinition>, Option<tempfile::TempDir>)> {
    let (scan_root, tempdir) = resolve_root(path)?;
    let plugin_dirs = find_plugin_dirs(&scan_root)?;
    if plugin_dirs.is_empty() {
        anyhow::bail!(
            "no plugins found under {} (expected SKILL.md in the root or in its direct subdirectories)",
            path.display()
        );
    }
    let mut skills = Vec::with_capacity(plugin_dirs.len());
    for dir in &plugin_dirs {
        skills.push(skills::load_skill_from_dir(dir)?);
    }
    Ok((skills, tempdir))
}

/// Validate a plugin path without loading anything (used for fail-fast checks).
/// Returns the number of plugins found.
pub fn validate_plugin_dir(path: &str) -> anyhow::Result<usize> {
    let (skills, _tempdir) = discover(Path::new(path))?;
    Ok(skills.len())
}

impl Agent {
    /// Discover and load plugins from `path` (FR-044-02/03).
    ///
    /// Returns the number of plugins (skills) loaded. The loaded set is kept
    /// alive on the agent; dropping the agent cleans up any extracted zip.
    pub fn load_plugin_dir(&mut self, path: &str) -> anyhow::Result<usize> {
        let (skills, tempdir) = discover(Path::new(path))?;
        // Make the skills resolvable through the normal search path so that
        // `execute_skill_by_name` finds them.
        let mut new_paths: Vec<String> = Vec::new();
        for skill in &skills {
            if let Some(parent) = skill.dir.parent() {
                let p = parent.to_string_lossy().into_owned();
                if !self.skill_manager.config.paths.iter().any(|existing| existing == &p)
                    && !new_paths.contains(&p)
                {
                    new_paths.push(p);
                }
            }
        }
        self.skill_manager.config.paths.extend(new_paths);
        for skill in &skills {
            self.skill_manager.register_loaded_skill(skill.clone())?;
        }
        let count = skills.len();
        self.loaded_plugins.push(LoadedPluginSet { skills, _tempdir: tempdir });
        Ok(count)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn write_skill(dir: &Path, name: &str, body: &str) -> PathBuf {
        let skill_dir = dir.join(name);
        std::fs::create_dir_all(&skill_dir).unwrap();
        std::fs::write(
            skill_dir.join(SKILL_MD),
            format!("---\nname: {name}\ndescription: {name} plugin\n---\n{body}"),
        )
        .unwrap();
        skill_dir
    }

    fn make_zip(zip_path: &Path, entries: &[(&str, &str)]) {
        let file = std::fs::File::create(zip_path).unwrap();
        let mut zw = zip::ZipWriter::new(file);
        let opts = zip::write::SimpleFileOptions::default();
        for (name, content) in entries {
            if name.ends_with('/') {
                zw.add_directory(*name, opts).unwrap();
            } else {
                zw.start_file(*name, opts).unwrap();
                zw.write_all(content.as_bytes()).unwrap();
            }
        }
        zw.finish().unwrap();
    }

    #[test]
    fn rejects_nonexistent_path() {
        let tmp = tempfile::tempdir().unwrap();
        let missing = tmp.path().join("nope");
        let err = resolve_root(&missing).unwrap_err();
        assert!(err.to_string().contains("does not exist"));
    }

    #[test]
    fn rejects_file_that_is_not_zip() {
        let tmp = tempfile::tempdir().unwrap();
        let f = tmp.path().join("plugin.txt");
        std::fs::write(&f, "not a zip").unwrap();
        let err = resolve_root(&f).unwrap_err();
        assert!(err.to_string().contains("not a .zip"));
    }

    #[test]
    fn rejects_directory_without_plugins() {
        let tmp = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(tmp.path().join("empty-sub")).unwrap();
        let found = find_plugin_dirs(tmp.path()).unwrap();
        assert!(found.is_empty());
    }

    #[test]
    fn discovers_direct_children_plugins() {
        let tmp = tempfile::tempdir().unwrap();
        write_skill(tmp.path(), "alpha", "alpha body");
        write_skill(tmp.path(), "beta", "beta body");
        let dirs = find_plugin_dirs(tmp.path()).unwrap();
        assert_eq!(dirs.len(), 2);
        let mut skills: Vec<_> = dirs
            .iter()
            .map(|d| skills::load_skill_from_dir(d).unwrap())
            .collect();
        skills.sort_by(|a, b| a.name.cmp(&b.name));
        assert_eq!(skills[0].name, "alpha");
        assert_eq!(skills[1].name, "beta");
    }

    #[test]
    fn discovers_single_plugin_root() {
        let tmp = tempfile::tempdir().unwrap();
        std::fs::write(
            tmp.path().join(SKILL_MD),
            "---\nname: solo\ndescription: solo plugin\n---\nbody",
        )
        .unwrap();
        let dirs = find_plugin_dirs(tmp.path()).unwrap();
        assert_eq!(dirs.len(), 1);
    }

    #[test]
    fn zip_roundtrip_loads_plugins() {
        let tmp = tempfile::tempdir().unwrap();
        let zip_path = tmp.path().join("plugins.zip");
        make_zip(
            &zip_path,
            &[
                ("plug-a/SKILL.md", "---\nname: plug-a\ndescription: a\n---\nbody a"),
                ("plug-b/SKILL.md", "---\nname: plug-b\ndescription: b\n---\nbody b"),
            ],
        );
        let (scan_root, tempdir) = resolve_root(&zip_path).unwrap();
        assert!(tempdir.is_some());
        let dirs = find_plugin_dirs(&scan_root).unwrap();
        assert_eq!(dirs.len(), 2);
        let names: Vec<String> = dirs
            .iter()
            .map(|d| skills::load_skill_from_dir(d).unwrap().name)
            .collect();
        assert!(names.contains(&"plug-a".to_string()));
        assert!(names.contains(&"plug-b".to_string()));
    }

    #[test]
    fn zip_with_path_traversal_entries_does_not_escape() {
        let tmp = tempfile::tempdir().unwrap();
        let zip_path = tmp.path().join("evil.zip");
        make_zip(
            &zip_path,
            &[
                ("../escape.txt", "x"),
                ("/abs/escape.txt", "x"),
                ("good/SKILL.md", "---\nname: good\ndescription: g\n---\nbody"),
            ],
        );
        let (scan_root, _tmp) = resolve_root(&zip_path).unwrap();
        assert!(!tmp.path().join("escape.txt").exists());
        let dirs = find_plugin_dirs(&scan_root).unwrap();
        assert_eq!(dirs.len(), 1);
    }

    #[test]
    fn invalid_zip_bytes_are_reported() {
        let tmp = tempfile::tempdir().unwrap();
        let f = tmp.path().join("broken.zip");
        std::fs::write(&f, b"not really a zip").unwrap();
        let err = resolve_root(&f).unwrap_err();
        assert!(err.to_string().contains("zip"));
    }
}
