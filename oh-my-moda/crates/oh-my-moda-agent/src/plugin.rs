//! Plugin loading (REQ-044 FR-044-01..04, REQ-045 FR-045-01..04).
//!
//! Minimal viable design, aligned with the existing skill architecture:
//! a **plugin** is a bundle of one or more skills. A *plugin root* is either
//!
//!   1. a directory, or
//!   2. a `.zip` archive (extracted to a temporary directory at load time),
//!
//! whose layout is described in [`layout`] (standard `skills/<name>/SKILL.md`
//! plus the manifest `skills` key, a single root `SKILL.md`, or `<name>/SKILL.md`).
//!
//! Each plugin is a skill directory exactly as understood by
//! `skills::load_skill_from_dir` (SKILL.md + optional executable script).
//! Loading a plugin = discovering its skill(s), making them findable through
//! the normal skill search path, and registering them as loaded in this
//! session (`SkillManager::register_plugin_skill`).
//!
//! Deliberately out of scope (minimal viable design, see QA report):
//!   * dynamic-library/native plugins (no `libloading`, no ABI concerns)
//!   * inter-plugin dependencies (each plugin is self-contained)
//!   * multiple `--plugin-dir` flags (single path per invocation)
//!   * versioning / conflict resolution (first-loaded name wins for the
//!     session registry; on-disk discovery order is sorted)

use crate::agent::Agent;
use crate::skill_catalog::PluginSkills;
use crate::skills::{self, SkillDefinition};
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;

/// 外掛資料目錄的 id（FR-311-07）：已安裝為登記名稱，命令列指定為 `<名稱>-inline`。
/// 英數、`_`、`-` 以外的字元換成 `-`；名稱為空時用 `plugin`。
pub fn data_id(name: &str, installed: bool) -> String {
    let clean: String = name.chars().map(|c| if c.is_ascii_alphanumeric() || c == '_' || c == '-' { c } else { '-' }).collect();
    let base = if clean.is_empty() { "plugin".to_string() } else { clean };
    if installed { base } else { format!("{base}-inline") }
}

/// `~/.ommd/plugins/data/<id>`；沒有家目錄時為 `None`。
pub fn data_dir_for(id: &str) -> Option<PathBuf> {
    dirs::home_dir().map(|home| home.join(".ommd").join("plugins").join("data").join(id))
}

pub mod hooks;
mod layout;
mod loading;
pub mod manifest;
mod unsupported;
pub use layout::version;
pub use loading::{check_loadable, discover_loadable};

/// Result of discovering the plugins inside a plugin root.
///
/// Holds on to the temporary extraction directory (when loading from a .zip)
/// so the extracted files outlive plugin execution; dropped when the owning
/// `Agent` is dropped.
pub struct LoadedPluginSet {
    /// Skills discovered in the plugin root (sorted by path for determinism).
    pub skills: Vec<SkillDefinition>,
    /// 外掛名稱：技能對模型的名稱前綴（`<外掛>:<技能>`）。
    pub name: String,
    /// 載入的 hook（依來源順序）；同名外掛已載入時為空（FR-311-04）。
    hooks: Vec<hooks::load::PluginHook>,
    root: PathBuf,
    /// 資料目錄 `~/.ommd/plugins/data/<id>/`；沒有家目錄時為 `None`（此時 hook 不執行）。
    data_dir: Option<PathBuf>,
    /// 解壓縮目錄（.zip）。所有複製共用，子代理與背景工作執行 hook 時目錄仍存在。
    _tempdir: Option<Arc<tempfile::TempDir>>,
}

impl Clone for LoadedPluginSet {
    fn clone(&self) -> Self {
        LoadedPluginSet {
            skills: self.skills.clone(),
            name: self.name.clone(),
            hooks: self.hooks.clone(),
            root: self.root.clone(),
            data_dir: self.data_dir.clone(),
            _tempdir: self._tempdir.clone(),
        }
    }
}

impl LoadedPluginSet {
    /// 外掛載入的 hook（依來源順序）。
    pub fn hooks(&self) -> &[hooks::load::PluginHook] {
        &self.hooks
    }

    /// 執行期用的外掛 hook；沒有 hook 時為 `None`。
    pub fn runtime_hooks(&self) -> Option<oh_my_moda_hooks::PluginHooks> {
        if self.hooks.is_empty() {
            return None;
        }
        Some(oh_my_moda_hooks::PluginHooks {
            name: self.name.clone(),
            root: self.root.clone(),
            data_dir: self.data_dir.clone(),
            groups: self.hooks.iter().map(|h| (h.event.clone(), h.group.clone())).collect(),
            keep_alive: Arc::new(self._tempdir.clone()),
        })
    }

    /// 供技能目錄掃描的位置（REQ-291）。
    pub(crate) fn skill_dirs(&self) -> PluginSkills {
        PluginSkills {
            plugin: self.name.clone(),
            root: self.root.clone(),
            data_dir: self.data_dir.clone(),
            skill_dirs: self.skills.iter().map(|s| s.dir.clone()).collect(),
        }
    }
}

impl Agent {
    /// 目前會話所有外掛的執行期 hook（依載入順序）。設定檔 hook 與之共用同一執行端（SA-348 裁決 1）。
    pub fn plugin_hooks(&self) -> Vec<oh_my_moda_hooks::PluginHooks> {
        self.loaded_plugins.iter().filter_map(LoadedPluginSet::runtime_hooks).collect()
    }
}

const SKILL_MD: &str = "SKILL.md";

fn is_zip_path(path: &Path) -> bool {
    path.extension().map(|e| e.eq_ignore_ascii_case("zip")).unwrap_or(false)
}

/// Reject archive entries whose name could escape the extraction directory.
pub fn safe_enclosed_name(name: &str) -> Option<PathBuf> {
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

/// FR-311-05：保留執行權限，去除 setuid、setgid、sticky；擁有者可讀寫（`| 0o600`）。
#[cfg(unix)]
fn apply_entry_mode(path: &Path, mode: u32) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode((mode & 0o777) | 0o600))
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
        #[cfg(unix)]
        let mode = entry.unix_mode();
        let mut out = std::fs::File::create(&out_path)
            .map_err(|e| anyhow::anyhow!("cannot write {}: {e}", out_path.display()))?;
        let mut reader = entry;
        std::io::copy(&mut reader, &mut out)
            .map_err(|e| anyhow::anyhow!("cannot extract {}: {e}", rel.display()))?;
        #[cfg(unix)]
        if let Some(mode) = mode.filter(|m| m & 0o170000 != 0o120000) {
            apply_entry_mode(&out_path, mode)
                .map_err(|e| anyhow::anyhow!("cannot set permissions on {}: {e}", rel.display()))?;
        }
    }
    Ok((tmp, dest))
}

/// 安全地將 zip 解壓縮到指定目錄 `dest_dir`（項目名經 `safe_enclosed_name`
/// 檢查，拒絕 `..`、絕對路徑與非一般目錄項目，避免逃出解壓目錄）。
/// 回傳解壓後的根目錄（即 `dest_dir`）。
pub fn extract_zip_into(zip_path: &Path, dest_dir: &Path) -> anyhow::Result<PathBuf> {
    let file = std::fs::File::open(zip_path)
        .map_err(|e| anyhow::anyhow!("cannot open zip file {}: {e}", zip_path.display()))?;
    let mut archive = zip::ZipArchive::new(file)
        .map_err(|e| anyhow::anyhow!("cannot read zip archive {}: {e}", zip_path.display()))?;
    for i in 0..archive.len() {
        let mut entry = archive
            .by_index(i)
            .map_err(|e| anyhow::anyhow!("cannot read zip entry #{i} in {}: {e}", zip_path.display()))?;
        let Ok(name) = entry.name() else {
            continue;
        };
        let Some(rel) = safe_enclosed_name(&name) else {
            // Skip entries that would escape the extraction directory.
            continue;
        };
        let out_path = dest_dir.join(&rel);
        if entry.is_dir() {
            std::fs::create_dir_all(&out_path)
                .map_err(|e| anyhow::anyhow!("cannot create {}: {e}", out_path.display()))?;
            continue;
        }
        if let Some(parent) = out_path.parent().map(Path::to_path_buf) {
            std::fs::create_dir_all(&parent)
                .map_err(|e| anyhow::anyhow!("cannot create {}: {e}", parent.display()))?;
        }
        #[cfg(unix)]
        let mode = entry.unix_mode();
        let mut out = std::fs::File::create(&out_path)
            .map_err(|e| anyhow::anyhow!("cannot write {}: {e}", out_path.display()))?;
        let mut reader = entry;
        std::io::copy(&mut reader, &mut out)
            .map_err(|e| anyhow::anyhow!("cannot copy {}: {e}", rel.display()))?;
        #[cfg(unix)]
        if let Some(mode) = mode.filter(|m| m & 0o170000 != 0o120000) {
            apply_entry_mode(&out_path, mode)
                .map_err(|e| anyhow::anyhow!("cannot set permissions on {}: {e}", rel.display()))?;
        }
    }
    Ok(dest_dir.to_path_buf())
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
        .map_err(|e| anyhow::anyhow!("failed to download plugin from '{url}': {}", oh_my_moda_model::tls::describe_error(&e)))?;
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

/// Skill directories under `root`; any invalid `skills` path is an error.
fn find_plugin_dirs(root: &Path) -> anyhow::Result<Vec<PathBuf>> {
    let found = layout::scan(root)?;
    if !found.problems.is_empty() {
        anyhow::bail!("{}", found.problems.join("; "));
    }
    Ok(found.dirs)
}

/// Discover and fully validate the plugins under `path`.
///
/// Returns the parsed skills plus the tempdir guard (if the plugins came from
/// a zip extraction). The caller owns the guard and must keep it alive as
/// long as the skills are used.
// Verified: discover function is public (pub) to ensure plugin command builds correctly
/// 安裝用：整個外掛不載入（PreToolUse 等的 hook 錯誤）時也失敗，不寫入登錄檔（REQ-311 FR-311-22）。
pub fn discover(path: &Path) -> anyhow::Result<(Vec<SkillDefinition>, Option<tempfile::TempDir>)> {
    discover_with(path, true)
}

/// `check_hooks` 為假時不檢查 hook：`plugin validate` 的 hook 錯誤已由 `hooks::check` 逐項回報，避免重複。
fn discover_with(path: &Path, check_hooks: bool) -> anyhow::Result<(Vec<SkillDefinition>, Option<tempfile::TempDir>)> {
    let (skills, tempdir, present) = discover_any(path, check_hooks)?;
    // FR-333-02：沒有技能但含有其他元件（MCP、代理、命令…）時仍可安裝與驗證。
    if skills.is_empty() && !present {
        return Err(layout::not_found(path));
    }
    Ok((skills, tempdir))
}

/// 同 [`discover_with`]，但沒有任何技能時回傳空清單；第三個值為外掛是否含有任何元件。
fn discover_any(path: &Path, check_hooks: bool) -> anyhow::Result<(Vec<SkillDefinition>, Option<tempfile::TempDir>, bool)> {
    let (scan_root, tempdir) = resolve_root(path)?;
    let mut skills = Vec::new();
    for dir in find_plugin_dirs(&scan_root)? {
        skills.push(skills::load_skill_from_dir(&dir)?);
    }
    if check_hooks {
        let name = loading::plugin_name(&scan_root, &path.to_string_lossy());
        hooks::load::load(&scan_root).map_err(|p| anyhow::anyhow!(loading::fatal_hook_message(&name, &p)))?;
    }
    let present = unsupported::present(&scan_root);
    Ok((skills, tempdir, present))
}

/// 驗證有清單檔的外掛目錄中的技能，回傳數量；有清單就不要求有技能（D-264）。
pub fn validate_optional_skills(path: &str) -> anyhow::Result<usize> {
    discover_any(Path::new(path), false).map(|(skills, _tempdir, _present)| skills.len())
}

/// Validate a plugin path without loading anything (used for fail-fast checks).
/// Returns the number of plugins found.
pub fn validate_plugin_dir(path: &str) -> anyhow::Result<usize> {
    let (skills, _tempdir) = discover_with(Path::new(path), false)?;
    Ok(skills.len())
}

#[cfg(test)]
mod extract_tests;
#[cfg(test)]
mod runtime_tests;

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
