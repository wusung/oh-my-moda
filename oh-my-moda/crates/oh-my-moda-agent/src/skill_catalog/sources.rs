//! 各技能來源的掃描。

use super::{frontmatter, SkillEntry, SkillSource};
use oh_my_moda_config::link_registry::locate;
use std::path::{Path, PathBuf};

/// 命令子目錄的最大深度（避免符號連結迴圈）。
const MAX_COMMAND_DEPTH: usize = 8;

/// 一個已載入外掛的技能目錄。
#[derive(Debug, Clone)]
pub struct PluginSkills {
    pub plugin: String,
    /// 外掛根目錄；根目錄本身就是技能時，技能名取 frontmatter `name` 或外掛名。
    pub root: PathBuf,
    /// 資料目錄；沒有家目錄時為 `None`。
    pub data_dir: Option<PathBuf>,
    pub skill_dirs: Vec<PathBuf>,
}

/// 掃描起點。
#[derive(Debug, Clone, Default)]
pub struct SkillRoots {
    pub home: Option<PathBuf>,
    pub cwd: PathBuf,
    /// 設定 `skills.paths`。
    pub configured: Vec<PathBuf>,
    pub plugins: Vec<PluginSkills>,
    /// 所有技能共用的變數（專案目錄、會話 id）。
    pub variables: Vec<(&'static str, String)>,
}

/// 依優先序收集所有來源（未去重）。ommd 目前沒有內建技能；新增時在此以
/// [`SkillSource::Builtin`] 加入。
pub(super) fn collect(roots: &SkillRoots, warnings: &mut Vec<String>) -> Vec<SkillEntry> {
    // `--restricted`：只留外掛（此時只有 `--plugin-dir`／`--plugin-url`）與絕對路徑的 `skills.paths`
    // （此時只來自 `--settings`／managed；相對路徑會指進專案）。
    let restricted = oh_my_moda_config::restricted::active();
    let user = roots.home.as_ref().filter(|_| !restricted).map(|h| h.join(".claude"));
    let projects: Vec<PathBuf> = project_dirs(&roots.cwd)
        .into_iter()
        .filter(|_| !restricted)
        .map(|d| d.join(".claude"))
        .filter(|d| Some(d) != user.as_ref())
        .collect();
    let configured = roots.configured.iter().filter(|p| !restricted || p.is_absolute()).cloned();
    let mut out = Vec::new();
    if let Some(user) = &user {
        scan_skills(&locate(&user.join("skills")), SkillSource::User, &mut out, warnings);
    }
    for base in projects.iter().map(|p| p.join("skills")).chain(configured) {
        scan_skills(&locate(&base), SkillSource::Project, &mut out, warnings);
    }
    if let Some(user) = &user {
        scan_commands(&locate(&user.join("commands")), "", 0, &mut out, warnings);
    }
    let first = out.len();
    for base in &projects {
        scan_commands(&locate(&base.join("commands")), "", 0, &mut out, warnings);
    }
    out[first..].iter_mut().for_each(|e| e.from_project = true);
    for plugin in &roots.plugins {
        scan_plugin(plugin, &mut out, warnings);
    }
    out
}

/// 起始目錄往上到 repo 根（含 `.git` 者），近的在前；不在 repo 內時只有起始目錄。
pub(crate) fn project_dirs(cwd: &Path) -> Vec<PathBuf> {
    let up: Vec<PathBuf> = cwd.ancestors().map(Path::to_path_buf).collect();
    let end = up.iter().position(|d| d.join(".git").exists()).unwrap_or(0);
    up.into_iter().take(end + 1).collect()
}

/// `base` 下依檔名排序的項目；目錄不存在時為空。
fn sorted_children(base: &Path) -> Vec<PathBuf> {
    let mut paths: Vec<PathBuf> =
        std::fs::read_dir(base).into_iter().flatten().flatten().map(|e| e.path()).collect();
    paths.sort();
    paths
}

fn scan_skills(base: &Path, source: SkillSource, out: &mut Vec<SkillEntry>, warnings: &mut Vec<String>) {
    for dir in sorted_children(base) {
        let file = dir.join("SKILL.md");
        if file.is_file() {
            let name = file_name(&dir);
            push(load(&file, source, |_| name), &file, out, warnings);
        }
    }
}

fn scan_commands(base: &Path, prefix: &str, depth: usize, out: &mut Vec<SkillEntry>, warnings: &mut Vec<String>) {
    for path in sorted_children(base) {
        if path.is_dir() {
            if depth < MAX_COMMAND_DEPTH {
                scan_commands(&path, &format!("{prefix}{}:", file_name(&path)), depth + 1, out, warnings);
            }
        } else if path.extension().is_some_and(|e| e == "md") {
            let stem = path.file_stem().unwrap_or_default().to_string_lossy();
            let name = format!("{prefix}{stem}");
            // 命令檔不支援 frontmatter `name`（對標 Claude Code）。
            let entry = load(&path, SkillSource::Command, |_| name).map(|e| SkillEntry { alias: None, ..e });
            push(entry, &path, out, warnings);
        }
    }
}

fn scan_plugin(plugin: &PluginSkills, out: &mut Vec<SkillEntry>, warnings: &mut Vec<String>) {
    let text = |path: &Path| path.to_string_lossy().into_owned();
    let mut variables = vec![("CLAUDE_PLUGIN_ROOT", text(&plugin.root))];
    variables.extend(plugin.data_dir.as_deref().map(|dir| ("CLAUDE_PLUGIN_DATA", text(dir))));
    for dir in &plugin.skill_dirs {
        let file = dir.join("SKILL.md");
        let entry = load(&file, SkillSource::Plugin, |declared| {
            if *dir == plugin.root {
                declared.unwrap_or(&plugin.plugin).to_string()
            } else {
                file_name(dir)
            }
        });
        let qualify = |n: String| format!("{}:{n}", plugin.plugin);
        let entry = entry.map(|mut e| {
            e.variables.extend(variables.iter().cloned());
            SkillEntry { name: qualify(e.name), alias: e.alias.map(qualify), ..e }
        });
        push(entry, &file, out, warnings);
    }
}

fn file_name(path: &Path) -> String {
    path.file_name().unwrap_or_default().to_string_lossy().into_owned()
}

/// 解析一個技能檔；`name` 由 frontmatter `name` 決定呼叫名稱。
fn load(file: &Path, source: SkillSource, name: impl FnOnce(Option<&str>) -> String) -> anyhow::Result<SkillEntry> {
    let parsed = frontmatter::parse(&oh_my_moda_config::link_registry::read_to_string(file)?)?;
    let name = name(parsed.name.as_deref());
    if name.is_empty() || name.chars().any(|c| c.is_control() || c.is_whitespace()) {
        anyhow::bail!("invalid skill name {name:?}");
    }
    let dir = file.parent().unwrap_or(file);
    let dir = dir.canonicalize().unwrap_or_else(|_| dir.to_path_buf());
    Ok(SkillEntry {
        alias: parsed.name.filter(|n| *n != name),
        name,
        source,
        from_project: source == SkillSource::Project,
        description: parsed.description,
        when_to_use: parsed.when_to_use,
        disable_model_invocation: parsed.disable_model_invocation,
        user_invocable: parsed.user_invocable,
        allowed_tools: parsed.allowed_tools,
        skill_override: Default::default(),
        arguments: parsed.arguments,
        variables: vec![("CLAUDE_SKILL_DIR", dir.to_string_lossy().into_owned())],
        dir,
        body: parsed.body,
    })
}

fn push(entry: anyhow::Result<SkillEntry>, file: &Path, out: &mut Vec<SkillEntry>, warnings: &mut Vec<String>) {
    match entry {
        Ok(e) => out.push(e),
        Err(e) => warnings.push(format!("skipped {}: {e}", file.display())),
    }
}
