//! 把外掛載入會話。與 [`super::discover`]（安裝、驗證用，任一技能損壞即失敗）不同，
//! 載入時只略過損壞的技能（REQ-291 FR-291-02）；全部損壞才算失敗。

use super::{find_plugin_dirs, resolve_root, LoadedPluginSet};
use crate::agent::Agent;
use crate::skills::{self, SkillDefinition};
use std::path::{Path, PathBuf};

/// 可載入的外掛內容。
pub struct LoadablePlugin {
    pub skills: Vec<SkillDefinition>,
    /// 被略過的技能與原因。
    pub skipped: Vec<String>,
    root: PathBuf,
    tempdir: Option<tempfile::TempDir>,
}

/// 找出 `path`（目錄或 .zip）下可載入的技能。
pub fn discover_loadable(path: &Path) -> anyhow::Result<LoadablePlugin> {
    let (root, tempdir) = resolve_root(path)?;
    let dirs = find_plugin_dirs(&root)?;
    if dirs.is_empty() {
        anyhow::bail!(
            "no plugins found under {} (expected SKILL.md in the root or in its direct subdirectories)",
            path.display()
        );
    }
    let (mut skills, mut skipped, mut first_error) = (Vec::new(), Vec::new(), None);
    for dir in &dirs {
        match skills::load_skill_from_dir(dir) {
            Ok(skill) => skills.push(skill),
            Err(e) => {
                skipped.push(e.to_string());
                first_error.get_or_insert(e);
            }
        }
    }
    match first_error {
        Some(e) if skills.is_empty() => Err(e),
        _ => Ok(LoadablePlugin { skills, skipped, root: root.canonicalize().unwrap_or(root), tempdir }),
    }
}

/// 啟動前檢查外掛路徑能否載入（不載入）。
pub fn check_loadable(path: &str) -> anyhow::Result<()> {
    discover_loadable(Path::new(path)).map(|_| ())
}

/// 外掛名稱：manifest 的 `name`，否則取來源路徑或 URL 的最後一段（去除 `.zip`）。
fn plugin_name(root: &Path, source: &str) -> String {
    let manifest = [".claude-plugin/plugin.json", "plugin.json"].iter().find_map(|file| {
        let text = std::fs::read_to_string(root.join(file)).ok()?;
        let value: serde_json::Value = serde_json::from_str(&text).ok()?;
        value.get("name")?.as_str().map(str::trim).filter(|n| !n.is_empty()).map(str::to_string)
    });
    manifest.unwrap_or_else(|| {
        let last = |s: &str| Path::new(s).file_name().map(|n| n.to_string_lossy().into_owned());
        let source = source.split(['?', '#']).next().unwrap_or(source);
        let name = last(source).or_else(|| last(&root.to_string_lossy())).unwrap_or_default();
        name.strip_suffix(".zip").map(str::to_string).unwrap_or(name)
    })
}

impl Agent {
    /// Discover and load plugins from `path` (FR-044-02/03).
    ///
    /// Returns the number of plugins (skills) loaded. The loaded set is kept
    /// alive on the agent; dropping the agent cleans up any extracted zip.
    pub fn load_plugin_dir(&mut self, path: &str) -> anyhow::Result<usize> {
        self.load_plugin_from(path, path)
    }

    /// 同 [`Self::load_plugin_dir`]；`source` 為沒有 manifest 時決定外掛名稱的來源
    /// （下載的外掛為 URL、已安裝的外掛為登記名稱）。
    pub fn load_plugin_from(&mut self, path: &str, source: &str) -> anyhow::Result<usize> {
        let LoadablePlugin { skills, skipped, root, tempdir } = discover_loadable(Path::new(path))?;
        for reason in skipped {
            eprintln!("Warning: skipped plugin skill: {reason}");
        }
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
        let name = plugin_name(&root, source);
        self.loaded_plugins.push(LoadedPluginSet { skills, name, root, _tempdir: tempdir });
        Ok(count)
    }
}

#[cfg(test)]
mod tests;
