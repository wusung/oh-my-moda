//! 把外掛載入會話。與 [`super::discover`]（安裝、驗證用，任一技能損壞即失敗）不同，
//! 載入時只略過損壞的技能與不合法的 `skills` 路徑（REQ-291 FR-291-02、D-131）；沒有任何技能可用才算失敗。
//! 外掛 hook 只解析並保存（REQ-311 批次 1a，不執行）；整個外掛不載入時回傳錯誤。

use super::{hooks, layout, mcp, resolve_root, unsupported, LoadedPluginSet};
use crate::agent::Agent;
use crate::skills::{self, SkillDefinition};
use oh_my_moda_config::printable::printable;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// 可載入的外掛內容。
pub struct LoadablePlugin {
    pub skills: Vec<SkillDefinition>,
    /// 被略過的技能或路徑與原因。
    pub skipped: Vec<String>,
    /// 外掛的 hook（只保存，不執行）。
    pub hooks: Vec<hooks::load::PluginHook>,
    /// 被略過或降級的 hook 與原因（`skipped` 為假表示仍載入）。
    pub hook_problems: Vec<hooks::load::Problem>,
    /// 外掛的 MCP 伺服器設定（只解析）與沒有啟動的項目。
    pub mcp: mcp::Loaded,
    root: PathBuf,
    tempdir: Option<tempfile::TempDir>,
}

/// 找出 `path`（目錄或 .zip）下可載入的技能、hook 與 MCP 設定。hook 或 MCP 的整個外掛失敗回傳 `Err`。
pub fn discover_loadable(path: &Path) -> anyhow::Result<LoadablePlugin> {
    let (root, tempdir) = resolve_root(path)?;
    let layout::SkillDirs { dirs, problems: mut skipped } = layout::scan(&root)?;
    let mut skills: Vec<SkillDefinition> = Vec::new();
    for dir in &dirs {
        match skills::load_skill_from_dir(dir) {
            // 同一會話的技能名稱不可重複，先列出的優先。
            Ok(skill) if skills.iter().any(|s| s.name == skill.name) => {
                skipped.push(format!("duplicate skill name '{}' in {}", skill.name, skill.dir.display()));
            }
            Ok(skill) => skills.push(skill),
            Err(e) => skipped.push(e.to_string()),
        }
    }
    let name = plugin_name(&root, &path.to_string_lossy());
    let loaded = hooks::load::load(&root).map_err(|p| anyhow::anyhow!(fatal_hook_message(&name, &p)))?;
    let mcp = mcp::load(&root).map_err(|p| anyhow::anyhow!(mcp::fatal_message(&name, &p)))?;
    // FR-333-02：沒有技能但含有其他元件時，載入結果為零個技能（不是錯誤）。
    if skills.is_empty() && !unsupported::present(&root) {
        return Err(if skipped.is_empty() { layout::not_found(path) } else { anyhow::anyhow!(skipped.join("; ")) });
    }
    Ok(LoadablePlugin {
        skills,
        skipped,
        hooks: loaded.hooks,
        hook_problems: loaded.problems,
        mcp,
        root: root.canonicalize().unwrap_or(root),
        tempdir,
    })
}

/// 啟動前檢查外掛路徑能否載入（不載入，也不印 hook 警告；警告只在 [`Agent::load_plugin_from`] 印一次）。
pub fn check_loadable(path: &str) -> anyhow::Result<()> {
    discover_loadable(Path::new(path)).map(|_| ())
}

/// hook 的一行警告：外掛名稱、檔案、原因，以及它的 hook 沒有執行（略過時）。名稱與路徑經 `printable`；不含 hook 內容。
pub(super) fn hook_warning(name: &str, p: &hooks::load::Problem) -> String {
    let outcome = if p.skipped { "，它的 hook 沒有執行" } else { "" };
    format!("plugin \"{}\": {}：{}{outcome}", printable(name), printable(&p.file), printable(&p.reason))
}

/// 整個外掛不載入時的錯誤訊息（`--plugin-dir` 結束碼 1；已安裝的外掛印為警告後略過）。
pub(super) fn fatal_hook_message(name: &str, p: &hooks::load::Problem) -> String {
    format!(
        "plugin \"{}\": {}：{}，整個外掛不載入，它的 hook 沒有執行",
        printable(name),
        printable(&p.file),
        printable(&p.reason)
    )
}

/// 外掛名稱：manifest 的 `name`，否則取來源路徑或 URL 的最後一段（去除 `.zip`）。
pub(super) fn plugin_name(root: &Path, source: &str) -> String {
    let manifest = layout::manifests(root).find_map(|value| {
        value.get("name")?.as_str().map(str::trim).filter(|n| !n.is_empty()).map(str::to_string)
    });
    manifest.unwrap_or_else(|| {
        let last = |s: &str| Path::new(s).file_name().map(|n| n.to_string_lossy().into_owned());
        let source = source.split(['?', '#']).next().unwrap_or(source);
        let name = last(source).or_else(|| last(&root.to_string_lossy())).unwrap_or_default();
        name.strip_suffix(".zip").map(str::to_string).unwrap_or(name)
    })
}

/// 警告每則只印一次（同一外掛、同一原因不重複）。
fn print_once(lines: &[String]) {
    let mut printed: Vec<&String> = Vec::new();
    for line in lines {
        if !printed.contains(&line) {
            eprintln!("Warning: {line}");
            printed.push(line);
        }
    }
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
        self.load_plugin_inner(path, source, false)
    }

    /// 已安裝的外掛（登記名稱為資料目錄的 id，FR-311-07）；`name` 同時作為來源。
    pub fn load_installed_plugin(&mut self, path: &str, name: &str) -> anyhow::Result<usize> {
        self.load_plugin_inner(path, name, true)
    }

    fn load_plugin_inner(&mut self, path: &str, source: &str, installed: bool) -> anyhow::Result<usize> {
        let LoadablePlugin { skills, skipped, hooks: plugin_hooks, hook_problems, mcp, root, tempdir } =
            discover_loadable(Path::new(path))?;
        for reason in skipped {
            eprintln!("Warning: skipped plugin skill: {}", printable(&reason));
        }
        let name = plugin_name(&root, source);
        let mut warnings = Vec::new();
        // FR-311-03：同名技能只略過該技能；已載入者優先，hook 與其他技能照常載入。
        // 規則：明確指定載入的外掛（--plugin-dir/--plugin-url，`registered == None`）
        // 技能名優先，與之同名的已安裝外掛技能略過並警告；已安裝外掛彼此不去重，
        // 讓不同外掛的同名技能在目錄層並存（<外掛>:<技能>，見 skill_catalog，Skill 工具
        // 以全名載入各自；裸名與 `/名稱` 指向第一個載入者，REQ-291 AC-291-16b、
        // REQ-311 FR-311-03）。
        let taken: Vec<String> = self
            .loaded_plugins
            .iter()
            .filter(|p| p.registered.is_none())
            .flat_map(|p| p.skills.iter().map(|s| s.name.clone()))
            .collect();
        let mut kept = Vec::new();
        for skill in skills {
            if taken.contains(&skill.name) {
                warnings.push(format!(
                    "plugin \"{}\": skill '{}' is already loaded, skipped",
                    printable(&name),
                    printable(&skill.name)
                ));
                continue;
            }
            self.skill_manager.register_plugin_skill(skill.clone(), &name)?;
            kept.push(skill);
        }
        let count = kept.len();
        if let Some(warning) = unsupported::warning(&root, &name) {
            warnings.push(warning); // REQ-333 FR-333-01
        }
        // 警告來自 hook 的問題與數量無關（hooks.json 損壞時數量為 0，仍須印出）。
        warnings.extend(hook_problems.iter().map(|p| hook_warning(&name, p)));
        warnings.extend(mcp.problems.iter().map(|p| mcp::warning(&name, p)));
        // FR-311-03／裁決 3：同名外掛只執行先載入者的 hook 與 MCP 伺服器；後者的略過並警告一次。
        let name_taken = self.loaded_plugins.iter().any(|p| p.name == name);
        let plugin_hooks = if name_taken && !plugin_hooks.is_empty() {
            warnings.push(format!(
                "plugin \"{}\": a plugin with the same name is already loaded, its hooks are skipped",
                printable(&name)
            ));
            Vec::new()
        } else {
            plugin_hooks
        };
        let servers = if name_taken && !mcp.servers.is_empty() {
            warnings.push(format!(
                "plugin \"{}\": a plugin with the same name is already loaded, its MCP servers are skipped",
                printable(&name)
            ));
            Vec::new()
        } else {
            mcp.servers
        };
        print_once(&warnings);
        // 資料目錄 id：已安裝用登記名稱（與 uninstall 相同），命令列指定用外掛名稱加 `-inline`（裁決 4）。
        let data_dir = if installed {
            super::data_dir_for(&super::data_id(source, true))
        } else {
            super::data_dir_for(&super::data_id(&name, false))
        };
        let tempdir = tempdir.map(Arc::new);
        let registered = installed.then(|| source.to_string());
        self.loaded_plugins.push(LoadedPluginSet {
            skills: kept,
            name,
            hooks: plugin_hooks,
            mcp: servers,
            registered,
            root,
            data_dir,
            _tempdir: tempdir,
        });
        Ok(count)
    }
}

#[cfg(test)]
mod tests;
